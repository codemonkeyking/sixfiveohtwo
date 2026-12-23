# Tasks

Write each task's test first and see it fail for the expected reason. Compare whole pages with a Go reference that follows the pixel rules in the specs. Run the full gates in group 6 only.

## 1. Ovals

- [x] 1.1 Test that `$E3F1`–`$E3FD` hold five JMPs and that `include/kernal.asm` names them and the polygon pointers; then add the table, with entries not yet written returning at once, and the names. Tests pass.
- [x] 1.2 Test FOVAL against the reference for radii 0, 1, 3, 20, 40 and 255, unequal radii, centers at each edge and at negative X, and at most 60,000 cycles at radius 40; then add the row span and the new body and remove the old one. Tests pass.
- [x] 1.3 Test OVAL against the reference for the same cases; then add it. Tests pass.
- [x] 1.4 Describe FOVAL and OVAL in `docs/kernal.md`, with the change from box to oval. The text matches the spec.

## 2. Rectangles

- [x] 2.1 Test FRECT (corners in each order, one pixel, each edge clipped, wholly off screen, whole page within 1,500 cycles); then add it. Tests pass.
- [x] 2.2 Test RECT (the same cases, one row, one column, no edge where clipped); then add it. Tests pass.
- [x] 2.3 Describe both in `docs/kernal.md`. The text matches the spec.

## 3. Polygons

- [x] 3.1 Record LINE's pixels for lines in all eight directions, then test that they stay the same and that the 200-pixel line takes at most 80,000 cycles; move its stepping into the shared segment routine with a signed 16-bit row. Tests pass, and the clock's tests still pass.
- [x] 3.2 Test POLY (0, 1, 2, 3 and 20 points, corners off each edge, limits -4096 and 4095); then add it. Tests pass.
- [x] 3.3 Test FPOLY against the reference (triangle, concave, star, horizontal sides, clipped on each edge, random polygons of 3 to 16 points) and that 17 points set carry and change nothing; then add it. Tests pass.
- [x] 3.4 Test, for all six shapes, `BANKSEL` 0 to 3, the soft switches and the zero page listed in the spec. Tests pass.
- [x] 3.5 Describe POLY and FPOLY in `docs/kernal.md`, with the table layout, work area, RAMRD warning and cost of far-off points. Add a Godog scenario that fills a polygon; it passes.
- [x] 3.6 Lower the pins in `rom/free_test.go` by exactly the bytes used, at most 1,500, and note ADR 0118 there. `go test ./rom` passes.

## 4. C and the example

- [x] 4.1 Test a C program that uses every wrapper, including `k_fpoly` with 17 points; then add them to `include/go65.h` and a new `lib/go65/shapes.s`, move `k_foval` only if the library needs it, and describe them in `docs/c.md`. Tests pass.
- [x] 4.2 Test that `examples/shapes.asm` draws each shape filled and outlined, one of them clipped, and restores text after a key; then write it to ADR 0049's rules. The test passes, and a `-headless -screenshot` picture looks right.

## 5. Records

- [x] 5.1 Write ADR 0118 (FOVAL's change, entry addresses, polygon format and fill rule, clipping, cycles before and after for FOVAL, FRECT and LINE). List it in `docs/adr/README.md` and `AGENTS.md`.
- [x] 5.2 Update the ROM ranges in `docs/memory-map.md` and `docs/hardware.md`, and the entries and example in `README.md`. They agree with `rom/kernal.asm`.
- [x] 5.3 Update the deck slides `kernal`, `kcall`, `memmap`, `hwmap`, `examples`, `glance` and `next` where they changed, and republish those files. The live artifact shows them.

## 6. Integration

- [x] 6.1 Run `make test`, `make lint` and `make bdd`; all pass.
- [x] 6.2 Run `go run ./cmd/go65 examples/shapes.asm`; the shapes look right in the window.
