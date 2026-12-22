# 105. I/O page low, programs from $0A00, and ROM from $D000

Date: 2026-12-21

## Status

Accepted

Supersedes the address layout of [ADR 0064](0064-rom-above-d000.md) (I/O page `$D000`–`$D0FF`, ROM from `$D100`) and the program origin `$0800` of [ADR 0067](0067-aux-video-banks.md).

## Context

[ADR 0103](0103-hardware-design.md) and [ADR 0104](0104-hardware-design-follows-the-memory-map.md) found a revised map cheaper to decode and roomier for devices. Prebuilt ROM images and new I/O-page devices (timer, sound, joystick, serial) would freeze the old map, so it changes first.

## Decision

- The I/O page is `$0800`–`$09FF` (512 bytes). Every register keeps its low byte (`$D070` is `$0870`, `$D0C0` is `$08C0`); `$0900`–`$09FF` is spare and reads `$00`.
- Programs load from `$0A00` (assembler default origin, `load.Program`, `osfs.ProgramBase`, every example and `/bin` program, the cc65 and mcc startup). `$0400`–`$07FF` stays OS RAM.
- ROM is `$D000`–`$FFFF`. The monitor extension is `$D000`–`$D8FF` and the OS shell `$D900`–`$EFFF` (syscall table `$D900`, cold entry `$D91E`).
- One predicate, `computer.Protected`, names the I/O page and ROM. `FirstFirmware`, `FirstFirmwareChange`, memory manager fetch, and file device reads use it, so `L`, `A`, `RUN`, `go65`, and the shell refuse files that write either range.

## Consequences

- Programs and sources written for `$0800`, `$D0xx`, `$D100`, or `$DAxx` must be reassembled against the updated `include/*.asm` and `go65.h`; `make clib` rebuilds the C runtime.
- The extension and shell keep their size; the old I/O page is now ROM-backed.
- `docs/hardware.md` describes the built map and the paper design needs no queued-revision table.
- Prebuilt ROM images and the I/O-page devices can now freeze this layout.
