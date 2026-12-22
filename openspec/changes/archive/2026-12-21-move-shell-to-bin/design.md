# Design

## Context

Observed: `rom/shell.asm` is one image at `$D900` (3,700 bytes) plus the loader at `$EA00` (1,010 bytes). It starts with the syscall jump table, then `syscall`/`filecall` stubs, the prompt, built-ins, pipeline parser, queue, and `ld*` loader. The host starts it at `SHELL` `$D91E`, and sends stopped programs to `SHABORT` `$D921` and the monitor's `X`/`Q` to `SHWARM` `$D924` (`osreq.go`). Programs return to the shell with RTS. `vi`, `make`, `cc` already live as `examples/bin/*.asm` and load through exec. `mcc -overlay` owns `$7800`–`$C7FF` (20 KB); C programs link up to the stack at `$C800`–`$CFFF` (`go65.cfg`). ROM has 1,106 bytes free.

## Goals / Non-Goals

**Goals:** free about 3 KB of ROM; the shell is an ordinary `/bin` image; same prompt, built-ins, pipelines and queue behavior; same ROM entry addresses.

**Non-Goals:** changing built-in behavior; prebuilt images (row 14); reloading the shell after each program; a ROM fallback shell.

## Decisions

- **What stays in ROM.** The `$D900` table, `syscall`/`filecall` stubs, `sys_exec`/`sys_load`, `sys_queue`, the loader (`ldrun`, `ldimg`), and a boot stub: about 1.7 KB. Task 1 measures the split; anything the syscall stubs call that is shell-only moves.
- **Where `/bin/sh` runs.** `$BB00`–`$C7FF`, 3,328 bytes, resident. The overlay window shrinks to `$7800`–`$B7FF` (16 KB); the stack stays at `$C800`. Alternatives rejected: the bottom of program RAM (moves every `$0A00` origin) and moving the C stack (touches the cc65 runtime). Slot offsets in banks 2 and 3 stay; only the 20 KB limit becomes 16 KB.
- **Entry table.** `sh.asm` starts at `$BB00` with `JMP shell`, `JMP abort`, `JMP prompt`. ROM `SHABORT` and `SHWARM` jump to `$BB03` and `$BB06` after checking `$BB00` holds `$4C`; with no shell, `SHWARM` jumps to the monitor.
- **Boot.** `SHELL` (cold) loads `/bin/sh` with `sys_load`, which never consults `NativeBuild` (so it cannot answer `EBUILD` before a shell exists), trying the image, then `/bin/sh.asm`. It sets a loader flag that allows `$BB00`–`$C7FF`, runs `JMP (ENTRY)`, and on failure prints the text and enters `MONITOR` (`$F000`). Alternative: `sys_exec`, rejected for the `EBUILD` reason.
- **Protection.** The loader refuses `$BB00`–`$C7FF` unless the boot flag is set; the host build (`assembleInto`, `loadable`, `FirstFirmware`-style checks) refuses it except for the path `/bin/sh` or `/bin/sh.asm`. Both name the address (`writes shell memory at $XXXX`). `go65.cfg` ends MAIN at `$BB00`.
- **Tests and roots.** Test roots and `features/` mount a root that already holds `bin/sh.asm` copied from `examples/bin/sh.asm`; one helper does it. `make run` mounts `examples/`, which holds it.
- **Overlay window.** `OverlayBase` stays `$7800`; the window size, `MCOVSIZE`, the default `-segsize`, and the loader's `$5000` limit become `$4000`/16,000.

## Risks / Trade-offs

- Resident 3,328 bytes may be smaller than `sh.asm` → measure in task 1; the region and window sizes are the only knobs, in one table.
- Programs that use `$BB00`–`$C7FF` stop working, including cc65 programs near the old limit → check every `/bin` tool and example links below `$BB00` (task 4).
- Boot assembles about 3 KB on the host each start → acceptable; a prebuilt `bin/sh` image skips it.
- The shell's `ARGBUF`, `CWDBUF`, queue and stage state stay in OS RAM and banks, not in the shell image, so a shell reload would keep them.

## Migration Plan

Split `shell.asm` first with the ROM still assembling both halves in place, run the suite, then place the shell at `$BB00` and drop it from ROM. Rollback is one revert.

## Measured while applying

- `sh.asm` was 3,429 bytes with `clear`; moving its palette and screen reset to the ROM entry `SYSCLEAR` brought it under 3,328, so the region starts at `$BB00` rather than `$B800`.
- The cc65-built `mcc` was 958 bytes too large for `$B800` after packing the function table (2 bytes each), moving the global offsets, enum values and member offsets to bank 2, and a 64-byte input block. At `$BB00` it needs 32 more bytes of margin from a smaller string pool and `MAXFUNCS`/`MAXGLOBS` of 210.
- With a 16 KB window the self-compiled compiler needs more than four segments, so the store has six 16 KB slots and `fsig` holds a 3-bit segment number.
- `cpp` built by `mcc` ends at `$C4E6` with a 5,120-byte pool; a 2,304-byte pool puts it under `$BB00`, and `crt.asm` now refuses a program whose data reaches the shell.
