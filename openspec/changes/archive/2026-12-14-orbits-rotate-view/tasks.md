# Tasks

## 1. Rotate and move

- [x] 1.1 In `examples/orbits.asm` set the Sun to (100, 100) and make `ppix` and `vdisp` map offset (dx, dy) to (−dy, dx) before adding the Sun's position; update the header comment
- [x] 1.2 Make the same change in the Go model (`planetPx` and the Voyager pixel) in `internal/computer/orbits_model_test.go`

## 2. Tests

- [x] 2.1 Move the tests that read pixel (200, 100) and the Sun's disk to (100, 100)
- [x] 2.2 Test that Voyager is right of the Sun and on screen at 13 years, and still on screen at 20 years
- [x] 2.3 Check Neptune's orbit stays inside the bitmap and the 6502 matches the model frame by frame

## 3. Docs and checks

- [x] 3.1 Update the `orbits` card on `docs/deck/slides/examples.html` if it mentions the layout
- [x] 3.2 Run `make test`, `make lint`, and `make bdd`
