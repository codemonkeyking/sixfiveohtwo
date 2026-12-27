# 161. The ROM is a committed image, built by the machine's own assembler

Date: 2026-12-26

## Status

Accepted

## Context

Every process assembled the four ROM sources before the first computer started. That took 6 ms, made `crates/computer` depend on the assembler, and meant that creating a computer could fail. There was no file that was the ROM. [hardware.md](../hardware.md) asked to freeze the layout before images are built; the joystick, the RAM under the ROM and the serial port were the last changes planned near it, and none of them touched the ROM.

## Decision

- **`rom/rom.bin` is the ROM**: 12,288 bytes for `$D000`–`$FFFF`, with 0 where no source writes. `crates/rom` embeds it and `crates/computer` loads it. It is the content of the ROM chip in the hardware design, from offset `$1000` of the 16 KB part.
- **`make tools` builds it with `asm`**, after the tools ([ADR 0159](0159-no-more-cc65.md)). `asm` writes an image from low to high and refuses an origin that goes back, so the sections of each source are sorted first. Every section has a fixed origin, so no label moves.
- **Two tests compare it**: one with the host assembler, in milliseconds, one with `asm`. The sources stay the truth.
- **`Computer::new` cannot fail** and returns a computer.
- The shell and the commands of `/bin` stay sources that the host assembles, because a root may have its own.

## Consequences

- After an edit in `rom/`, run `make tools`; until then the machine has the old ROM and a test fails.
- `make tools` runs on the ROM that is there. If a broken one was committed, take the last good `rom/rom.bin` from git first.
- Both assemblers give the same bytes for all four sources, 6,747 lines, which is the largest comparison of the two so far.
- A new entry or routine still fits into the gaps, 829 bytes in all. The addresses of entries were fixed before this.
