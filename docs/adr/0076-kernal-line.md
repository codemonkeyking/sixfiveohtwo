# 76. A kernal LINE for hires lines

Date: 2026-12-14

## Status

Accepted

## Context

Drawing a line on the 320×200 bitmap meant every program carrying its own Bresenham loop over HPLOT. The analog clock in C (`examples/bin/clock.c`) had one, and `orbits.asm` and later programs would too. The kernal already had HPLOT, HLINE (a horizontal copy), FOVAL, and HCHAR.

## Decision

- **LINE at `$FFF6`.** A is the color, `$12`/`$13` and the Y register are the start, `$14`/`$15` (`LINEX1`) and `$16` (`LINEY1`) the end. The jump stub is the next free slot after HCHAR. The inputs share HLINE's registers, since the two are never in flight together.
- **Bresenham over HPLOT,** both ends included, for all eight octants, with 16-bit signed error terms. A line whose start or end is outside X 0–319 or Y 0–199 draws nothing, so the error terms cannot overflow and the loop always ends. Clipping a partly visible line was left out for size.
- **Body at `$EE00`,** in the free ROM below the HCHAR body, because the kernal's own holes are too small. The shell, which ends at `$E11C`, can still grow to `$EDFF`.
- **Zero page.** LINE keeps its state in `$17`–`$1A` and `$1E`–`$23` (the FOVAL inputs and the HCHAR scratch, which it does not use at once), not in `$29`–`$3F`, which the monitor and shell own. It clobbers A, X, Y, and `$00`–`$03`, and leaves `$12`/`$13` at X1.

## Consequences

- The kernal has 28 entry points. C gets `k_line(x0, y0, x1, y1, color)`, and `clock.c` lost its own line routine.
- A line costs one HPLOT per pixel, so a long line is slow in cycles. Programs that draw many should draw once and BCOPY.
- A caller that keeps FOVAL radii in `$18`–`$1A` across a LINE call loses them.
