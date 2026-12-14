# Tasks

## 1. Display

- [x] 1.1 `internal/display/display.go`: `FormatBitmap(text, shown, other)` blends the shown page over the other (over opaque black) by palette alpha, with the alpha-255 fast path and an opaque result; `Device.Other` supplies the other page and `Flush` passes it.
- [x] 1.2 Tests: opaque pixels, half alpha, alpha 0, the other page over black, PAGE2 swapping the layers, opaque result, nil other page, and the window sink still receives the image.

## 2. Computer

- [x] 2.1 `internal/computer`: `Other()` returns the hires bank that is not shown; the hidden hires bank counts as video in `VideoBank`, `VideoStore` and the memory manager's repaint check; wire `Other` into the display device.
- [x] 2.2 Update the tests that said the hidden page is not video (memory-manager repaint, draw-back-page-then-flip) and add the hidden-page-write scenario.

## 3. Orbits

- [x] 3.1 `examples/orbits.asm`: planet palette tables alpha `$80`; Sun, Voyager and background stay 255; update the header comment.
- [x] 3.2 Tests: the trail shows through Jupiter at the encounter, a planet over black is half bright, and the Sun and trail stay opaque, using `display.FormatBitmap` on the machine's pages.

## 4. Docs and records

- [x] 4.1 ADR 0070 (layering by alpha) with its entry in `docs/adr/README.md` and the AGENTS.md list; a note in ADR 0067 that the other page can now show through.
- [x] 4.2 `docs/memory-map.md`, `docs/kernal.md` (SETPAL's alpha byte), README, and the deck slides `planes`, `glance` (ADR count), `examples` and `next`.

## 5. Integration

- [x] 5.1 Run `make test`, `go test ./...`, `make lint`, `make bdd`, and `openspec validate bitmap-alpha-blend`.
