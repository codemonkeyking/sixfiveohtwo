# Proposal

## Why

The bitmap plane can show motion, but gravity needs divide and square-root, and a single HPLOT pixel is too small for Sun, Earth, and Jupiter. A scaled three-body demo needs those kernal primitives and filled disks that clip to 320×200.

## What Changes

- Kernal UDIV, SDIV, and USQRT so gravity can compute `r` and `1/r³`.
- Kernal FOVAL: filled axis-aligned oval (a disk when the two radii match), Apple HGR origin, clipped to 0–319 and 0–199, A = palette index.
- `examples/orbits.asm`: 2D Sun–Earth–Jupiter, positions mapped into 320×200, BRK each frame, KEYLAT then TEXT.
- Visible bodies: SETPAL colors; Sun larger than Jupiter larger than Earth (FOVAL, not one-pixel HPLOT).
- ADR 0054, include names, README, `make orbits`. Jump-table bytes are in design.md.

## Capabilities

### New Capabilities

- `kernal-math`: Unsigned and signed divide and unsigned integer square-root for 6502 programs.
- `three-body-orbits`: Sun–Earth–Jupiter demo on the aux bitmap.

### Modified Capabilities

- `kernal-bitmap`: FOVAL filled oval on the aux plane.
- `kernal-text`: Include names the new JSRs and oval zero-page.
- `project-readme`: README names FOVAL, divide/sqrt, and `examples/orbits.asm`.

## Impact

`rom/kernal.asm`, `include/kernal.asm`, `examples/orbits.asm`, computer tests, `docs/kernal.md`, memory map, README, ADR 0054, Makefile `orbits`. No new Go modules. Jump table: UDIV `$FFB6`, SDIV `$FFB9`, USQRT `$FFBC` (the three stubs before TEXT). FOVAL JMP is `$FF00` (no sequential `$FFxx` slot left after SMUL). Bodies stay in `$F800`–`$FFEF`.
