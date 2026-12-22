# 64. Video tables low, I/O page at $D000, and read-only ROM from $D100

Date: 2026-12-12

## Status

Superseded by [ADR 0105](0105-io-page-low-and-rom-from-d000.md)

The text page, color RAM, and palette moved into aux bank 1, and the program origin to `$0800`, in [ADR 0067](0067-aux-video-banks.md). The I/O page and read-only ROM from `$D100` stood until ADR 0105 moved the I/O page to `$0800` and ROM to `$D000`.

## Context

Color RAM sat at `$D800`–`$DF7F`, the palette at `$E000`–`$E3FF`, and the IIe soft switches at `$C0xx` (ADR 0021, 0023, 0024, 0028, 0051). Firmware filled `$D000`–`$D7F9` (ADR 0063), `$E400`–`$EFFF`, and `$F000`–`$FFEF`. Nothing stopped a program, a deposit, or `L` from overwriting firmware. Programs loaded at `$0C00`, right next to the `$2000`–`$9FFF` window that RAMRD/RAMWRT switch to aux memory, so a program at `$2000` that turned on RAMRD would read its own code from aux.

## Decision

- Color RAM moves to `$0B80`–`$12FF`, right after the glyph page, with the same cell index. The palette moves to `$1300`–`$16FF`. The editor's status-row color is `$12B0` and its path buffer `$1700`.
- `$2000`–`$9FFF` is main RAM for data and the aux window. No program code runs there.
- Programs load at `$A000` (`load.Program`, the assembler's default origin, every example). `$A000`–`$CFFF` is one 12 KB program area.
- The soft switches move to the I/O page `$D000`–`$D0FF` and keep their IIe low bytes: RAMRD `$D002`/`$D003`, RAMWRT `$D004`/`$D005`, PAGE2 `$D054`/`$D055`, status `$D013`/`$D014`/`$D01C`. Only stores flip a switch. Other I/O-page loads read `$00` and other I/O-page stores do nothing. `$C000`–`$C0FF` is plain RAM.
- `$D100`–`$FFFF` is ROM. The computer's memory mapper ignores processor stores there. The ROM images are written straight into memory when the computer is created.
- The monitor extension moves to `$D100` (jump table `$D100`–`$D10F`, now with `RDKCUR` at `$D10F`). The cursor wait moves from `$EFAD` into it, because building the `$0B80` color pointer did not fit the old gap.
- `L`, `A`, `RUN`, and `go65 file.asm` refuse to write any byte in `$D000`–`$FFFF` and leave memory unchanged (`computer.FirstFirmware`, `computer.FirstFirmwareChange`).

## Consequences

- RAM, I/O, and ROM are three contiguous blocks: RAM below `$D000`, I/O at `$D000`, and ROM from `$D100`. Free ROM is one block after the monitor extension, up to `$E3FF`.
- Programs and outside sources written for `$0C00`, `$D800`, `$E000`, or `$C0xx` must be moved or re-assembled against `include/kernal.asm`.
- A program store into ROM is silently ignored, as real ROM behaves. Only the loaders report.
- Reading a switch never flips it, unlike PAGE2 on a real IIe.
- The bare `cpu.New()` processor is still flat RAM. Only a created computer has the I/O page and ROM.
- The text page, color RAM, and palette are ordinary RAM in `$0400`–`$16FF`. A program placed there by hand is overwritten by output.
- The address parts of ADR 0021, 0023, 0024, 0028, and 0051 and the `$D000` placement in ADR 0063 are superseded. Their other decisions stand.
