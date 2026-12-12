# 52. Kernal HLINE copies a scanline onto aux

Date: 2026-12-12

## Status

Accepted

## Context

HPLOT writes one aux pixel and recomputes Y×320 plus the RAMWRT/PAGE2 window each call. A 320×200 program such as Mandelbrot spends most of its draw time in that path. Filling a row from a buffer on main RAM needs one address setup.

## Decision

HLINE at `$FFCC` copies `$14`/`$15` bytes from `$16`/`$17` (main) onto aux starting at X `$12`/`$13` and row Y. It uses the same origin and bank window as HPLOT. A zero count or an out-of-range start is a no-op. Copy stops at offset 64 000.

## Consequences

- `$FFCC` is no longer a gap between HPLOT and WRAP.
- `$14`–`$17` are HLINE length and source; they are clobbered.
- Examples can plot a mixed-color row with one JSR after filling a 320-byte buffer.
