# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 4 only.

## 1. Window

- [x] 1.1 Add `crates/window` with `Screen`: tests for queued keys, closing, Ctrl+C with and without a program, the title, and the latest picture; then the code. They pass.
- [x] 1.2 Add the font with its license. Tests for the cell at 1 and 2 pixels a point, both colors of a cell, transparent palette entries, centering, the bitmap, and tiny sizes; then the painter. They pass.
- [x] 1.3 Test the table of keys against Go's; then the mapping from winit's events. It passes.
- [x] 1.4 Write `run` and the event loop. A test shows that work that opens nothing gives its result.

## 2. Speaker

- [x] 2.1 Add `crates/speaker`: port the tests of the queue, add those of the converter (equal rates, a tone at 48,000, channels); then the code. They pass.
- [x] 2.2 Connect `cpal`. On this Mac a tone is played and the queue has no gaps.

## 3. Program

- [x] 3.1 Port the window tests of `cmd/go65` (files, keys, titles, shell, vi, startup screen, speaker, `-nobeep`); then the window in runs and sessions, and `main.rs`. They pass.
- [x] 3.2 Test that closing the window ends a program that never reads keys, and completes its `-wav` file; then the code. It passes.
- [x] 3.3 Run by hand on this Mac: a file, the shell with the startup screen, typed keys, Ctrl+C, closing, and `carols` with its gaps counted. Each works, and a picture of the window shows sharp text.

## 4. Gates and docs

- [x] 4.1 Change `scripts/gates_test.go` for the window and the speaker, then `scripts/gates.sh`. `go test ./scripts` passes.
- [x] 4.2 Write ADR 0140 and list it in `docs/adr/README.md` and `AGENTS.md`; add the font and the packages to `NOTICE`; update `AGENTS.md`, `README.md` and `docs/backlog.md`, and the slides `glance`, `arch` and `next`, and republish those.
- [x] 4.3 Three deliberate faults (a swapped key, a lead that is left out, a closed window that is not seen) are each caught by a named test.
- [x] 4.4 Run `make test`, `make lint`, `make bdd` and `make rust`; all pass.
