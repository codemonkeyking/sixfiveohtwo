# Design

## Context

`clscmd` in `rom/monext.asm` already recognizes a digit then `/` and yields request 25 with the line in `$0200`. Go then parses, reads or writes the bank and prints through COUT (`internal/monitor/banks.go`). The memory manager (`MMMAIN`..`MMCMD`, `$0880`–`$088B`) already stashes and fetches bank bytes with no added cycles. It refuses banks outside 1–3 and drops fetches aimed at `$0800`–`$09FF` and `$D000`+.

## Goals / Non-Goals

**Goals:** identical output and errors; no host request; fits in the `$D000`–`$D8FF` window.
**Non-Goals:** new bank commands, longer rows, bank 0 through the mapper beyond plain loads and stores.

## Decisions

- **Fetch through a scratch row.** For a dump or examine, fetch up to 8 bytes into a zero-page scratch (`$40`-area is free in monext) with `MMCMD` fetch, then print with the existing `mhex`/`mout`. Bank 0 reads main directly. Alternative of a byte-at-a-time fetch is simpler but slower; row fetch is one command per row.
- **Deposit by stash.** Parse bytes into the scratch, then stash. Bank 0 stores directly. Validate the whole line before writing, as Go does, so a bad byte deposits nothing.
- **Reuse the error path.** A failed parse jumps to the monitor's `invalid command: ` printer, not a new string.
- **Preserve the operator's state.** Keep the `$00`–`$09` swap discipline (`kswap`) around kernal output.
- **Space.** The `$D000`–`$D8FF` window was full (ended `$D8A0`) and the routine is about 700 bytes, so it lives at a second origin `$E800`–`$EDFF` in free ROM after the shell, as HCHAR and LINE do. This is a ROM sub-allocation, so `memory-map.md`, `hardware.md` and the deck are updated.

## Risks / Trade-offs

- ROM budget may force trimming; mitigated by the firmware size test.
- Cycle totals of bank lines now include 6502 instructions; the existing "registers unchanged" tests must not assert exact cycles.
