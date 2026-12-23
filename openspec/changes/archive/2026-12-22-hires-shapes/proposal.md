# Proposal

## Why

Hires programs can plot pixels, runs and lines, but the kernal has no outlined shape, no polygon and no true filled oval. FOVAL is specified as an oval, yet it fills a box one HPLOT per pixel: a radius of 40 costs 1,735,555 cycles, about 1.7 seconds.

## What Changes

- **BREAKING** FOVAL (`$FF00`) fills the oval its spec describes instead of a box, a row at a time. No program in the repository calls it; one that wants the box uses FRECT.
- New kernal entries: OVAL (outline), RECT and FRECT (outlined and filled rectangle), POLY and FPOLY (outlined and filled polygon). Circles and squares are ovals and rectangles with equal sides.
- A polygon is a table of points. It may be concave or cross itself; the even-odd rule decides what is inside. FPOLY takes at most 16 points.
- Every shape is clipped to the screen. LINE keeps its rule that an end off screen draws nothing.
- `go65.h` gains wrappers for each entry, and a new example draws every shape.

Out of scope: thick lines, patterns, clipping LINE itself, and moving `examples/orbits.asm` off its own `disk` routine, because faster frames would change its fitted one-minute year.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `kernal-bitmap`: FOVAL's requirement is made exact, and outlines, rectangles and polygons are added.
- `kernal-text`: the kernal's address range gains the shape entries and routines, and the include file names them.
- `c-runtime`: C can draw the shapes.

## Impact

- `rom/kernal.asm`, `include/kernal.asm`, `include/go65.h`, a new `lib/go65/shapes.s`, `examples/shapes.asm`, and the free-ROM pins in `rom/free_test.go` (at most 1,500 of the 3,600 free bytes).
- `docs/kernal.md`, `docs/memory-map.md`, `docs/hardware.md`, `docs/c.md`, README, ADR 0118 and the status deck.
- No new I/O register, memory-manager command or dependency.
