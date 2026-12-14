# 67. Three aux video banks and a memory manager

Date: 2026-12-13

## Status

Accepted

## Context

The text page (glyphs `$0400`, colors `$0B80`, palette `$1300`) used 4.75KiB of main RAM below the OS buffers, so programs loaded at `$A000` and had only 12KiB of code space (ADR 0064, 0065). The single 64KiB aux bank held the bitmap, and PAGE2 picked the half of it that RAMRD/RAMWRT mapped into `$2000`–`$9FFF` (ADR 0051). There was no second hires page for flicker-free drawing. Wrapping every kernal text call in window save/restore code would cost ROM the kernal did not have.

## Decision

- **Three aux banks.** Bank 1 is the text bank: glyphs, colors, and the palette at their old offsets `$0400`/`$0B80`/`$1300`, with room above `$1700` for future sprites. Banks 2 and 3 are hires pages 1 and 2 (320×200, 8bpp). Main `$0400`–`$16FF` is ordinary RAM.
- **`BANKSEL` at `$D070`** picks which bank RAMRD/RAMWRT map into `$2000`–`$9FFF`: bits 1–0 the bank (0 leaves the window on main), bit 2 the high 32KiB half. It reads back and resets to `$02`.
- **PAGE2 is the shown hires page:** off shows bank 2, on shows bank 3. A program draws one page while the other is shown, then flips.
- **A memory manager at `$D080`–`$D08A`,** modeled on the C64 RAM Expansion Unit. The 6502 sets a main address, a bank and offset, a length, and stores a command to `MMCMD`: stash (main → bank), fetch (bank → main, never into `$D000`+), fill, or move within a bank (overlap-safe). The host runs it at once with no added cycles; `MMCMD` reads `$00`, or `$FF` for a bad bank or command.
- **The kernal uses the manager and never touches the switches.** CHROUT is two 1-byte stashes, SCROLL/RSCROLL two moves and two fills, CLS two fills, SETPAL/GETPAL a 4-byte stash/fetch, HPLOT a 1-byte stash, HLINE one stash, and BCLS one fill, on the bank in `BANKSEL`. The kernal shrank by 273 bytes; the monitor extension grew by 34 for the cursor and `n/` lines.
- **OS RAM moves to `$0400`–`$07FF`** (IOBUF `$0400`, CWDBUF `$0500`, ARGBUF `$0600`, vi's path `$0700`), and **programs load at `$0800`.**
- **The monitor reaches the banks with an Apple IIgs-style prefix:** `n/start.end`, `n/addr`, and `n/addr: bytes` for banks 0–3, where 0 is main memory. The ROM hands these lines to the host as request 25.

## Consequences

- Programs have `$0800`–`$CFFF` (50KiB) for code and data. `$2000`–`$9FFF` is plain main RAM while the window is off, so code can run there and call the kernal.
- A program that turns RAMRD on itself (vi) must keep its code and the data it reads outside `$2000`–`$9FFF`.
- Programs that wrote `$0400`/`$0B80`/`$1300` directly, used PAGE2 as the window half, or assumed the OS buffers at `$1800` must change. The examples and vi are updated.
- SCROLL, CLS and BCLS no longer cost 6502 cycles for their copying, so programs that pace themselves on screen work run faster at a given `-hz`; `orbits.asm` rescales its steps.
- Monitor dumps without a prefix show main RAM, not the screen; use `1/`.
- [ADR 0069](0069-bitmap-copy.md) adds a bank-to-bank copy command and `MMDBANK` at `$D08B` to the memory manager.
- [ADR 0070](0070-bitmap-alpha-blend.md) blends the shown hires page over the other by palette alpha, so the page that is not shown can now show through.
