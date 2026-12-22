# Design

## Context

ADR 0095: `SYSQUEUE` (`$D933`, request 31) appends to `h.queue`; request 28 (stage done) checks `EXITST`, drops the queue on nonzero, else `nextQueued` writes `LINE`/`COUNT`/`DFLAG=$80`. The shell already echoes and runs a line when `DFLAG` is set (`pr_next`). Bank 1 is free from `$1700` to `$F7FF` except the shell's stage list at `$FC00`; the shell reaches bank memory through the memory manager (`MMCMD`), as it does for the stage list.

## Goals / Non-Goals

**Goals:** the queue and its draining live in 6502 code and aux RAM; identical observable behavior and limits; the host loses all queue state.
**Non-Goals:** more than 16 lines, a larger line limit, a different exit-status protocol, any `make` change.

## Decisions

- **Aux bank 1, not main OS RAM.** Main `$0300`–`$07FF` has under 1 KiB of room and 16×80 bytes plus state does not fit without shrinking buffers. Bank 1 has room and already holds shell state. Slots are fixed 80 bytes (NUL-terminated); head and count are two bytes beside them, in the shell-owned area near `$FC00`. Apply picks exact addresses and records them in the memory map.
- **Ring buffer** so a pop is a head advance, not a 1.2 KiB shift.
- **`SYSQUEUE` is a plain routine, not a yield.** It must run while a program (not the shell) is the caller, so it may use only its own scratch: it saves and restores the zero-page bytes it touches or uses bytes the shell reserves for it, and returns carry set with `A = EFBIG` as the file syscalls do. It copies from `PATHPTR` via the memory manager, so it needs no bank switch.
- **The shell owns exit status.** `sys_stage` still ends the program on the host; afterward the shell reads `EXITST`, clears it, and either resets the queue (head and count) or pops. The host drops the `osExit` handling and `nextQueued`; `serviceStageDone` returns `COUNT` 0 and `DFLAG` 0 only.
- **Mid-pipeline stages** (`OMODE` nonzero) never pop, as today.
- **Request 31 is retired**, not reused, so a stale ROM image fails visibly with `ENOSYS`.
- **ADR 0106** records the move and supersedes only the queue-location part of ADR 0095.

## Risks / Trade-offs

- A program that overwrites bank 1 `$F000`+ or the queue's fixed bytes via the window corrupts the queue; the region is documented as OS-owned like `$FC00`.
- Shell ROM grows by roughly 100–150 bytes; `$D900`–`$EEFF` has room.
- The queue is lost on reset, as before.
