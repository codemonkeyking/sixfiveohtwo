# Tasks

## 1. Layout

- [x] 1.1 `examples/orbits.asm`: Sun at (200, 100); planet pixel radii 19, 26, 31, 38, 71, 96; Mercury's 19 px orbit replaces the 8 px clearance orbit; update the header comment (sqrt scale, 31 px per √AU).

## 2. Reference model

- [x] 2.1 `internal/computer` test helper: a Go model of the fixed-point planet phases, interpolated sine, Voyager integrator, flyby turn, and display map, matching the 6502 bit for bit.
- [x] 2.2 A fitting test (skipped unless run explicitly) that solves the launch velocity and δ_J for Jupiter at 1.495 years and Saturn at 3.187 years, within the plausible δ_J range, and prints the constants.

## 3. Voyager physics in 6502

- [x] 3.1 Voyager state (16.16 position, 1/2²⁴ AU-per-frame velocity), launch at Earth's 1977-09-05 position with the fitted velocity, and Sun-gravity semi-implicit Euler each frame.
- [x] 3.2 Interpolated 16-bit-angle planet positions and velocities for Jupiter and Saturn; sphere-of-influence tracking and the closest-approach turn by ±δ (cos/sin constants), keeping the planet-relative speed.
- [x] 3.3 Display map `Sun + (x, y)·31/√r` for Voyager and the trail; remove `voypos`'s interpolation segments, `JENC`/`SENC`, and `TJ`/`TS`.

## 4. Tests and docs

- [x] 4.1 Orbits tests: Sun pixel at (200, 100); Saturn at 96 px with its disk on screen; 4 AU drawn at 62 px; both encounters within 0.05 AU and the disk radius plus 1 px inside their windows; Jupiter raises heliocentric speed; flyby keeps the relative speed within 1%; 3.6 AU/yr ±15% at 3.5 years and receding; ≤1 px per frame on screen; trail points at launch, Jupiter and Saturn; the 6502 matches the Go model. Retune the frame-cycle bounds if needed.
- [x] 4.2 Update the orbits lines in `docs/kernal.md` and the README.

## 5. Integration

- [x] 5.1 Run `make test`, `go test ./...`, `make lint`, `make bdd`, and `openspec validate orbits-voyager-gravity`.
