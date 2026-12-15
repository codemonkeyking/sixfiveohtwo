# 73. An 8×8 hires font in text bank 1 and a kernal HCHAR

Date: 2026-12-14

## Status

Accepted

## Context

A program could write text on the 320×200 hires page only by plotting pixels itself. Bank 1 above `$1700` was reserved for sprites. The free ROM was a 116-byte hole in the kernal and the block after the shell (`$E11D`–`$EFFF`), measured by assembling the images.

## Decision

- **Size 8×8.** 95 glyphs for `$20`–`$7E` plus a blank `$7F`: 96 × 8 = 768 bytes. One byte is one pixel row, top first, bit 7 leftmost. That gives a 40×25 grid. A 5×7 font in a 6×8 cell is smaller (about 475 bytes) but column-major, so drawing needs shifts. A 4×6 font would match the 80 text columns but is hard to read.
- **Storage in bank 1 at `$F800`–`$FAFF`,** written by `computer.New` (`text.InitFont`) as the palette is. It is RAM, so a program can redefine glyphs, and it leaves `$1700` up free for sprites. A fill of that range erases it.
- **Glyph source.** The public-domain `font8x8_basic` table, bit-reversed at load.
- **HCHAR at `$FFF3`.** A is the character (outside `$20`–`$7E` draws as `$7F`), `$12`/`$13` the left X, Y the top row. `HCHINK` `$1B` is the ink index. Bit 7 of `HCHFLAG` `$1D` paints clear pixels with `HCHBACK` `$1C`; otherwise they are left alone. Each pixel goes through HPLOT, so it clips at the screen edges; X ≥ 320 or Y ≥ 200 draws nothing. It keeps `$12`/`$13` and clobbers A, X, Y, `$00`–`$08`, and `$1E`–`$22`.
- **The body is at `$EF00`–`$EF9A`** (155 bytes), in the free ROM after the shell, because the largest kernal hole is 116 bytes. The jump stub at `$FFF3` is in the table.

## Consequences

- The kernal has 27 entry points. The shell, which ends at `$E11C`, can grow up to `$EEFF`.
- A glyph costs up to 64 HPLOTs, so it is slow in cycles; a program that needs speed can draw a glyph once and BCOPY.
- Text is 8×8 only, with no proportional fonts and no string call.
