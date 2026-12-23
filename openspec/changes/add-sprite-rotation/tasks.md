# Tasks

Write each task's test first and see it fail for the expected reason. Compare whole pictures and pages with a Go reference that follows the formulas in the specs. Run the full gates in group 5 only.

## 1. Entries and rendering

- [x] 1.1 Test that `$EDF1` and `$EDF4` hold JMPs, that `$EDF7`–`$EDFF` still do, and that `include/kernal.asm` names `KSPRTURN`, `KTRNDRAW` and `TXTURNED`; then move the sprite routines down, add the entries returning at once, and add the names. New and existing sprite tests pass.
- [x] 1.2 Test SPRTURN against the reference for all 256 angles on a noise sprite, sprites 0 and 31, pictures 0 and 63, an old picture replaced, and the rest of bank 1 unchanged; then add it with its sine table. Tests pass.
- [x] 1.3 Test its refusals, at most 100,000 cycles at every angle, `BANKSEL` 0 to 3, RAMRD and RAMWRT on, main memory, and `$0A`–`$FF` kept; then fix what fails. Tests pass.
- [x] 1.4 Describe the picture format and SPRTURN in `docs/kernal.md`, with its time, the memory-manager registers it uses and the ragged lines. The text matches the spec.

## 2. Drawing

- [x] 2.1 Test TRNDRAW against the reference on both pages (palette rows, each flip, color 0, angle 0 equal to SPRDRAW, picture unchanged); then make SPRDRAW's body take the size and add TRNDRAW. New and existing sprite tests pass.
- [x] 2.2 Test clipping with each flip for columns -21 to 5 and 299 to 325, -32768 and 32767, and every Y from 0 to 255, at most 700 cycles in each case, picture 64 refused, and the state listed in the spec; then fix what fails. Tests pass, and SPRDRAW still takes at most 600 cycles.
- [x] 2.3 Describe TRNDRAW in `docs/kernal.md`, with the shared position, the rows above the page and flips after the turn. Add a Godog scenario to `features/kernal-sprites.feature` that turns and draws a sprite; it passes.
- [x] 2.4 Lower the ROM and loader-window pins in `rom/free_test.go` by exactly the bytes used, at most 520, and note ADR 0120 there. `go test ./rom` passes.

## 3. C and the example

- [x] 3.1 Test a C program that covers the `c-runtime` scenarios; then add the names and wrappers to `include/go65.h` and `lib/go65/sprites.s`, and describe them in `docs/c.md`. Tests pass.
- [x] 3.2 Test that `examples/spin.asm` renders 16 headings, leaves no trail after a frame, and restores text after a key; then write it to ADR 0049's rules, with a ship that spins as it crosses the page over a background kept on page 2. Add `make spin` and the file to the example lists in `internal/load/load_test.go` and `features/asm.feature`. Tests pass, and a `-headless -screenshot` picture looks right.

## 4. Records

- [x] 4.1 Write ADR 0120 (24×24 packed pictures, storage range, 6502 rendering instead of a command, entry addresses, measured cycles and ROM bytes). List it in `docs/adr/README.md` and `AGENTS.md`.
- [x] 4.2 Update `docs/memory-map.md` (bank 1 and ROM ranges), `docs/hardware.md` (turned pictures are plain RAM and need no new logic), and the entries and example in `README.md`. They agree with the code.
- [x] 4.3 Update the deck slides `kernal`, `kcall`, `memmap`, `planes`, `hwmap`, `hwbank`, `examples`, `glance` and `next` where they changed, and republish those files. The live artifact shows them.

## 5. Integration

- [x] 5.1 Run `make test`, `make lint` and `make bdd`; all pass.
- [ ] 5.2 Run `make spin`; the ship turns smoothly about its center in the window.
