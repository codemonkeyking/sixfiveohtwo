# 118. Hires shapes, filled and outlined

Date: 2026-12-22

## Status

Accepted

## Context

The kernal could plot pixels, runs and lines on a hires page, but had no outlined shape, no polygon and no true filled oval. FOVAL (`$FF00`) was specified as an oval and filled the box around it, one HPLOT per pixel ([ADR 0054](0054-kernal-div-sqrt-foval.md)). The jump table at `$FFB0`–`$FFF8` is full.

## Decision

- **FOVAL fills the oval.** The name, the spec and the C header already promised one, and no program in the repository called it. A program that wants the box calls FRECT.
- **Five new entries, just below the block entries:** OVAL `$E3F1`, RECT `$E3F4`, FRECT `$E3F7`, POLY `$E3FA`, FPOLY `$E3FD`. Their routines fill `$DFD0`–`$E3F0` and `$E624`–`$E7F6`.
- **Outlines follow one rule.** The outline of an oval or a rectangle is the part of the filled shape with a neighbor outside it. A polygon's outline is the lines LINE would draw.
- **Shapes are clipped to the page.** X is signed, and polygon points are signed both ways, from -4096 to 4095, which keeps the line arithmetic within 16 bits. LINE itself still draws nothing when an end is off screen.
- **Any polygon, by the even-odd rule.** FPOLY sorts each row's crossings, so concave and self-crossing polygons work. The caller lends it 16 bytes for each point, since the kernal has no RAM to give, and 16 points are the most, so that one index byte reaches the whole area.
- **Fill by rows.** Each row is one memory-manager fill. An oval's row widths come from adding and subtracting, without multiplying for each row. FRECT fills one row and copies it down with a rectangle command whose source stride is 0.
- **LINE and POLY share their stepping,** with a 16-bit row.
- The ovals and FPOLY save `$30`–`$3F` on the stack, so all shapes change only `$00`–`$09`, `$12`–`$23` and `$2F` in zero page.

Measured cycles:

| Work | Before | After |
|---|---|---|
| FOVAL, radius 1 | 2,551 | 2,316 |
| FOVAL, radius 3 | 13,279 | 3,942 |
| FOVAL, radius 20 | 445,555 | 16,059 |
| FOVAL, radius 40 | 1,735,555 | 29,965 |
| OVAL, radius 40 | | 46,078 |
| FRECT, whole page | | 360 |
| LINE, 200 pixels at a slope | 76,213 | 78,083 |

## Consequences

- An outside program that relied on FOVAL's box now gets an oval.
- LINE is 2.5% slower and also uses `$06`–`$08`.
- Free ROM falls by 1,449 bytes, from 3,600 to 2,151, and only 75 of them are left in `$D900`–`$E7FF`.
- A polygon side far off screen is still stepped pixel by pixel.
- `examples/orbits.asm` keeps its own `disk` routine: faster frames would change its year, which is fitted to one minute.
- The simulator does not charge for the bytes filled; hardware would stall for them ([hardware.md](../hardware.md)).
