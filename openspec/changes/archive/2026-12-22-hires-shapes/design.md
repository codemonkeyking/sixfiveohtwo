# Design

## Context

See proposal.md for motivation. What shapes the approach:

- The memory manager fills a run (command 2) and copies rectangles (command 7) at no cycle cost, so only setup per row or per shape counts.
- ROM has 3,600 free bytes. The largest hole is `$DF8E`–`$E3FF` (1,138 bytes), then `$E9C2`–`$EDFF` (1,086, the image loader's window) and `$E624`–`$E7FF` (476). The jump table at `$FFB0` is full, and PRINT's body follows the table at `$E400`.
- The kernal owns no spare RAM. The monitor uses `$29`–`$36`, and cc65 `$C0`–`$FF`.
- No program in the repository calls FOVAL or `k_foval`, although the `three-body-orbits` spec says orbits does; orbits uses its own `disk`.

Measured on the current code:

| Work | Cycles |
|---|---|
| FOVAL, radius 1 | 2,551 |
| FOVAL, radius 3 | 13,279 |
| FOVAL, radius 20 | 445,555 |
| FOVAL, radius 40 | 1,735,555 |
| LINE, 200 pixels at a slope | 76,213 |

## Goals / Non-Goals

**Goals:** one exact pixel rule for each shape, so tests compare whole pages with a Go reference.

**Non-Goals:** saving cycles in LINE, a rectangle-fill command in the memory manager, a general clipping window.

## Decisions

### FOVAL becomes the oval; the box moves to FRECT

The spec, the name and the C header already promise an oval, and nothing here depends on the box. Keeping the box and adding a sixth entry would leave a misnamed routine for good.

### Entries just below `$E400`

OVAL `$E3F1`, RECT `$E3F4`, FRECT `$E3F7`, POLY `$E3FA`, FPOLY `$E3FD` sit directly under the block entries, so the two tables read as one. Bodies end at `$E3F0` and start as late as they can; what does not fit goes in `$E624`–`$E7FF`. FOVAL keeps `$FF00`, and its old body is removed. A table at `$E000` was rejected because it splits the hole.

### Shared row span

One internal routine takes a signed left and right X, a signed row and a color. It drops or clips the span and issues one fill. All shapes but the filled rectangle draw through it or through the shared line.

### Ovals without multiplying per row

With E = rx²ry² − w²ry² − dy²rx², going one row out subtracts an odd multiple of rx², and while E is negative, w shrinks and an odd multiple of ry² is added back. Those multiples grow by constant steps, so after three UMULs each row needs only 32-bit adds. E stays within signed 32 bits for radii up to 255. For circles this gives the same half-width as the square root in orbits' `disk`.

The outline needs the half-width of the next row out: a row draws from `w(next) + 1` to `w` on each side, at least one pixel, and the last row draws whole. That is the "neighbor outside" rule in the spec, and it leaves no gaps.

### Rectangles

FRECT clips, fills its first row, then copies that row down with one rectangle command whose source stride is 0. The source row is not in the destination, so the copy never overlaps. RECT draws two spans and two clipped columns.

### Polygons

- **Outline.** LINE's stepping moves into a shared segment routine with a 16-bit signed row that skips off-screen pixels. LINE checks its ends as today and then uses it, which saves a second Bresenham. Clipping the ends instead would move pixels, since the slope would be rounded again. The range -4096 to 4095 keeps three times the longest side within 16 bits.
- **Fill.** Each side gets a record in the work area: first and last row, X and slope in 16.16 fixed point, and its crossing. For each row the active crossings are sorted by insertion and filled in pairs. A side covers its top row but not its bottom one, so a shared corner counts once. FPOLY then draws the outline, which covers horizontal sides, the bottom row and any rounding at the edges.
- **Even-odd, any shape.** Sorting crossings costs little over a convex-only fill and handles stars and concave shapes. A nonzero winding rule would need a direction per crossing for little gain.
- **Work area from the caller**, 16 bytes a point, since the kernal has no RAM to give. Sixteen points keep it within one page, so an 8-bit index reaches it all. `k_fpoly` holds 256 bytes for it in `shapes.s`, linked only into programs that use that file.

### Zero page

The shapes use the documented scratch and argument slots (`$00`–`$09`, `$12`–`$23`) and `$2F`, which FOVAL already uses. If a routine needs more, it saves `$30`–`$3F` on the stack and restores them.

## Risks / Trade-offs

- [An outside program relies on FOVAL's box] → say so in ADR 0118 and `docs/kernal.md`, and point to FRECT.
- [Up to 1,500 bytes of ROM go before sprites and prebuilt images] → pin the new free size in `rom/free_test.go`; at least 2,100 bytes stay free.
- [LINE slows down with a 16-bit row] → a cycle test holds the 200-pixel line to 80,000 cycles, and LINE's pixels are compared with those recorded before the change.
- [A side far off screen is still walked pixel by pixel, up to 8,192 steps] → document it; programs with such points can clip first.
- [The table and work area are reached through the CPU, so RAMRD and RAMWRT redirect them at `$2000`–`$9FFF`] → document it at the entries, as PRINT does.
- [The simulator charges nothing for filled bytes; hardware would stall] → `docs/hardware.md` already states the stall.
