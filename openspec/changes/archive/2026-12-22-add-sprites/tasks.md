# Tasks

Write each task's test first and see it fail for the expected reason. Compare whole pages with a Go reference that follows the pixel rules in the specs. Run the full gates in group 6 only.

## 1. Packed copy in the memory manager

- [x] 1.1 Test that `$0866` reads back and moves nothing, and move the "not a device" check in `mm_test.go` to `$0867`; then add `MMPAL`. Tests pass.
- [x] 1.2 Test command `$09` against a Go reference (palette rows, color 0, both starting nibbles, both directions, odd widths, negative source stride, offsets that wrap, `MMBANK` 0, zero rows and length, no added cycles, a repaint when a hires bank changes); then add it. Tests pass.
- [x] 1.3 Test the refusals (`MMDBANK` 0 and 4, `MMBANK` 4, command `$0A`); then extend them. Tests pass.
- [x] 1.4 Test that `include/kernal.asm` names `MMPAL` and `MMRECTP`; then add them. Describe the command in `docs/memory-map.md` and, with its logic and cost, in `docs/hardware.md`. Tests pass and the text matches the spec.

## 2. Writing sprites

- [x] 2.1 Test that `$EDF7`, `$EDFA` and `$EDFD` hold JMPs and that `include/kernal.asm` names them, `TXSPRITE` and the flip bits; then add the table, with entries not yet written returning at once, and the names. Tests pass.
- [x] 2.2 Test SPRPUT (sprites 0, 3 and 31, RAMRD on, 32 and 255 refused, the rest of bank 1 unchanged); then add it. Tests pass.
- [x] 2.3 Test SPRPLOT (every pixel of one sprite, first and last of sprites 0 and 31, the neighbor in the byte kept, color above 15, 32 refused); then add it. Tests pass.
- [x] 2.4 Describe the sprite format and both entries in `docs/kernal.md`. The text matches the spec.

## 3. Drawing sprites

- [x] 3.1 Test SPRDRAW against the reference on the page (color 0 see-through, palette rows, each flip, pages 1 and 2, sprite unchanged); then add it without clipping. Tests pass.
- [x] 3.2 Test clipping against the reference, with each flip, for columns -17 to 1 and 303 to 321, -32768 and 32767, and every Y from 0 to 255, and at most 600 cycles in each case; then add it. Tests pass.
- [x] 3.3 Test, for all three entries, `BANKSEL` 0 to 3, the soft switches, the zero page listed in the spec, and carry. Tests pass.
- [x] 3.4 Describe SPRDRAW in `docs/kernal.md`, with the palette row, the flips, the see-through color and the rows above the page. Add a Godog scenario that puts and draws a sprite; it passes.
- [x] 3.5 Lower the ROM and loader-window pins in `rom/free_test.go` by exactly the bytes used, at most 400, and note ADR 0119 there. `go test ./rom` passes.

## 4. C and the example

- [x] 4.1 Test a C program that covers the `c-runtime` scenarios; then add the names and wrappers to `include/go65.h` and a new `lib/go65/sprites.s`, and describe them in `docs/c.md`. Tests pass.
- [x] 4.2 Test that `examples/sprites.asm` draws its sprites over the background, leaves no trail after a frame, and restores text after a key; then write it to ADR 0049's rules. It keeps the background on hires page 2, copies it with BCOPY each frame, moves sprites across every edge, and shows one sprite in two palette rows and flipped. The test passes, and a `-headless -screenshot` picture looks right.

## 5. Records

- [x] 5.1 Write ADR 0119 (4-bit sprites, command `$09` and `MMPAL`, storage range, entry addresses, rows above the page, measured cycles and ROM bytes). List it in `docs/adr/README.md` and `AGENTS.md`.
- [x] 5.2 Update `docs/memory-map.md` (bank 1, I/O-page and ROM ranges, and the stale image-loader range `$EA00`–`$EDF1`), `docs/hardware.md` (the `$0860` slot, sprites as plain RAM, the same stale range), and the entries and example in `README.md`. They agree with the code.
- [x] 5.3 Update the deck slides `kernal`, `kcall`, `memmap`, `planes`, `mmregs`, `hwmap`, `hwbank`, `examples`, `glance` and `next` where they changed, and republish those files. The live artifact shows them.

## 6. Integration

- [x] 6.1 Run `make test`, `make lint` and `make bdd`; all pass.
- [ ] 6.2 Run `go run ./cmd/go65 examples/sprites.asm`; the sprites move smoothly in the window.
