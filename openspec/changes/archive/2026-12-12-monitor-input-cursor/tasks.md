# Tasks

## 1. Firmware cursor

- [x] 1.1 Pick free zero-page slots for the color pointer and saved byte (grep `rom/monitor.asm`, `rom/editor.asm`, `rom/kernal.asm`, `include/kernal.asm`) and note them in the `rom/monitor.asm` header comment; verify by grep that no other routine uses them.
- [x] 1.2 Add `rdkey_cur` in a `rom/monitor.asm` segment ending below `$F000`: scroll and set `CURROW` to 23 if it is 24, compute `$D800 + CURROW*80 + CURCOL`, save that color byte, store `PACKCOL` with nibbles swapped, `JSR RDKEY`, restore the saved byte, return the key in A. Change `get_line` to `JSR rdkey_cur`. Verify the monitor assembles and the session tests pass.
- [x] 1.3 Add a `rom/firmware_test.go` test that the monitor (including the cursor segment), editor, and kernal images do not overlap and the main monitor segment stays at or below `$F7F0`. Verify with `go test ./rom`.

## 2. Tests

- [x] 2.1 Add Go tests in `internal/monitor` (window/full session, no process spawn) for each spec scenario: `$D802` is `$07` after `* `; typing `1` restores `$D802` and sets `$D803`; Backspace after `12` moves it back to `$D803`; after `10` + Return no row-0 cell is `$07`. Verify with `go test ./internal/monitor`.
- [x] 2.2 Add a test that a GO'd program pausing at `RDKEY` leaves color RAM unchanged at `CURCOL`/`CURROW`, and a test for the row-24 wrap case (cursor drawn on row 23 after scroll). Verify with `go test ./internal/monitor`.
- [x] 2.3 Add a Godog scenario "Cursor after the prompt" to `features/hex-monitor.feature` (with step glue if needed). Verify with `make bdd`.

## 3. Integration

- [x] 3.1 Run `make test`, `make lint`, and `make bdd`; all pass with coverage thresholds met.
- [ ] 3.2 Run `go run ./cmd/go65`, confirm the block cursor sits after `* `, follows typing and Backspace, and is gone from finished lines.
