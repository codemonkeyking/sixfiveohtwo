# 120. Turned sprites are rendered to stored pictures

Date: 2026-12-22

## Status

Accepted

## Context

The sprites of [ADR 0119](0119-packed-sprites.md) can be flipped but not turned, so a ship that steers needs a drawn picture for each heading. A 16×16 square is about 22.6 pixels across its diagonal, so its turned picture does not fit in 16×16. The sprite routines may change only `$00`–`$09` in zero page, and the kernal does not touch the soft switches.

## Decision

- **SPRTURN `$EDF4`** turns a sprite clockwise by any of 256 angles and stores the result. A program renders its headings once and then draws them. **TRNDRAW `$EDF1`** draws one with SPRDRAW's palette rows, flips and clipping.
- **A turned picture is 24×24 pixels of 4 bits, 288 bytes,** so no angle cuts a corner and the palette row is still chosen at each draw.
- **64 of them in bank 1 at `$3000`–`$77FF`.** Picture p is at `$3000 + p × 288`. All are within reach of the window with `BANKSEL` `$01`. `$1700`–`$1FFF` and `$7800`–`$EFFF` stay free.
- **TRNDRAW takes the position of the unturned sprite** and starts 4 pixels up and left of it, so a turning sprite keeps its center. Rows 237–255 mean -19 to -1.
- **Rendered by 6502 code** that walks the picture and looks up the sprite pixel under each one. A memory-manager command would be faster, but needs two 16-bit accumulators, step registers and a range check in hardware, and stored pictures make the time matter little.
- **Sines are rounded to 1/256,** and the table stops at angle 61, since the rest of the quarter rounds to exactly 1. Right angles therefore copy every pixel.
- **SPRTURN keeps its work in memory-manager registers** that moving one byte leaves idle, instead of borrowing zero page.
- **One drawing routine for both sizes.** The entries extend ADR 0119's table downward, and the routines are now at `$EA79`–`$EDF0`.

Measured: SPRTURN takes at most 83,547 cycles, about five frames. TRNDRAW takes at most 496, and SPRDRAW at most 446, up from 329 because the size is now a variable.

## Consequences

- One sprite and 16 pictures give a ship 16 headings, for a little over a second of rendering.
- The nearest pixel is taken without smoothing, so thin lines look ragged between right angles. A program can touch up a picture.
- Flips come after the turn: a mirrored picture seems to turn the other way.
- Free ROM falls by 518 bytes, from 1,766 to 1,248, of which 183 are left in the hole below `$EE00`.
- Pictures outlive the program that rendered them, as sprites do.
- The hardware design needs no new logic: the pictures are plain RAM, and drawing one uses command `$09`.
