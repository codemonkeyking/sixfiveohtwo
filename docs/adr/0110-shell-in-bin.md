# 110. The shell is /bin/sh

Date: 2026-12-21

## Status

Accepted

## Context

The OS shell ([ADR 0065](0065-lightweight-os.md)) filled `$D900`–`$E773` of ROM, and the shell window and the image loader window ([ADR 0108](0108-image-loader-in-6502.md)) were nearly full. About 3 KB of that is the prompt, built-ins, pipeline parser, queue runner and line editor, which do not need to be in ROM: every syscall they use is a ROM entry, and programs return to the shell with RTS.

## Decision

- ROM keeps the `$D900` syscall jump table, the file-device stubs, the image loader, a boot stub, `SHABORT` and `SHWARM` stubs, and a new entry `SYSCLEAR` (`$D936`), which resets the palette and the text page for the `clear` built-in.
- The rest is `examples/bin/sh.asm`, assembled to `$BB00`–`$C7FF` (3,328 bytes) and resident while programs run. Its first nine bytes are `JMP shell`, `JMP abort`, `JMP prompt`, and its fourth `JMP` (`$BB09`) is `sys_queue`, which the ROM table's `SYSQUEUE` jumps to.
- The cold entry `SHELL` loads `/bin/sh`, else `/bin/sh.asm`, with `sys_load` (which never answers `EBUILD`) and runs it. With neither, it prints `no /bin/sh` and the reason and starts the monitor. `SHABORT` and `SHWARM` enter the shell if `$BB00` holds a `JMP`, else the monitor.
- Programs may not write `$BB00`–`$C7FF`. The 6502 loader refuses it with `writes shell memory at $XXXX` unless the boot stub set its flag (`$5B`); the host refuses it for every path but `/bin/sh` and `/bin/sh.asm`. A program built by `mcc` refuses to run if its data reaches `$BB00`. Both `go65.cfg` files end `MAIN` at `$BB00`; the C stack stays at `$C800`–`$CFFF`.
- The `mcc` overlay window shrinks from `$7800`–`$C7FF` (20 KB) to `$7800`–`$B7FF` (16 KB). Segments are at most 16 KB and the store has six 16 KB slots: four in bank 3, two in bank 2 from `$8000`. This supersedes the 20 KB window and slot offsets of [ADR 0091](0091-mini-c-overlays.md).
- To fit below `$BB00`, `mcc` keeps its global offsets, enum values and member offsets in aux bank 2, packs its function table into two bytes a function, and allows 210 functions and 210 globals. `cpp` uses a 2,304-byte scratch pool.

## Consequences

- ROM free space rose from 1,106 to 4,112 bytes.
- Programs have 3,328 bytes less RAM at the top of main memory; a program that used it must move or use an overlay.
- Every test root that boots the OS needs `bin/sh.asm`; `internal/testroot` installs it.
- The shell's source is an example program: it assembles on the host at boot, so the root must be able to find `include/os.asm` (`make run` and `examples/` do).
- This supersedes the shell-in-ROM parts of ADR 0065.
