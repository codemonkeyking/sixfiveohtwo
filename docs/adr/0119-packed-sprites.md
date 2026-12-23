# 119. Packed 4-bit sprites

Date: 2026-12-22

## Status

Accepted

## Context

The rectangle commands of [ADR 0116](0116-block-copy-and-print.md) can draw a picture with a see-through color, but a program had to set up eleven registers, find room for the picture and clip it. At a byte a pixel a 16×16 picture takes 256 bytes, and another 256 for each color scheme or direction. Unpacking smaller pixels in 6502 code would cost about 6,500 cycles a sprite by estimate, more than a third of 1/60 s.

## Decision

- **A sprite is 16×16 pixels of 4 bits, 128 bytes,** the left pixel of each pair in the high nibble. The hires pages stay at 8 bits.
- **32 sprites in bank 1 at `$2000`–`$2FFF`.** Sprite n is at `$2000 + n × 128`. `$1700`–`$1FFF` and `$3000`–`$EFFF` stay free.
- **Memory-manager command `$09`** copies a rectangle of packed pixels to whole bytes. `MMLEN` counts pixels. A nonzero nibble is written with a palette row above it, and a zero one is always left out; `MMKEY` is not used.
- **One new register, `MMPAL` (`$0866`):** bits 7–4 the palette row, bit 0 start each row at the low nibble, bit 1 read right to left. The first is needed to clip at odd columns and the second to mirror. Upside down needs only a negative source stride.
- **Three kernal entries** at the top of the largest ROM hole: SPRPUT `$EDF7` (write a sprite), SPRPLOT `$EDFA` (one pixel), SPRDRAW `$EDFD` (draw). Their routines are at `$EC7F`–`$EDF6`, and the table can grow downward. They return C=1 for a sprite above 31 and change only `$00`–`$09` in zero page.
- **SPRDRAW takes the palette row and both flips in X** and clips at every edge. Rows 241–255 mean -15 to -1, so a sprite can come in from the top. The shapes of [ADR 0118](0118-hires-shapes.md) treat a row as 0–255 instead.
- **Drawn, not overlaid.** A sprite changes the page. A program that moves sprites keeps the background on the other page and copies it back with BCOPY.

Measured: SPRDRAW takes at most 329 cycles, clipped and flipped or not.

## Consequences

- One picture serves 16 color schemes and four orientations.
- A sprite has 15 colors from one palette row. Rows 1 to 15 of the default palette are grays, so a program sets its own.
- Two pixels share a byte, so SPRPLOT fetches, changes and stashes it.
- Free ROM falls by 385 bytes, from 2,151 to 1,766.
- Sprites outlive the program that wrote them, so each program writes its own before drawing.
- Rotated pictures and packed fonts can use the same command.
- The simulator does not charge for the pixels; hardware would stall for them, 384 cycles for a whole sprite ([hardware.md](../hardware.md)).
