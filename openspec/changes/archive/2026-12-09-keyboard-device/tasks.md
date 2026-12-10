# Tasks

## 1. Keyboard device

- [x] 1.1 Add `internal/keyboard` that fills `$27` with bit 7 set, skips CR/LF, and leaves the latch empty on EOF. Verify `$31` → `$B1` with PC unchanged, `$0A` then `$31` → `$B1`, and EOF does not write `$27`.

## 2. go65 RDKEY

- [x] 2.1 On file-run RDKEY pause, flush the display, fill from the keyboard device, and resume; exit on RTS/unknown/EOF/Ctrl+C without the monitor. Verify a JSR `$FD0C` then RTS program with stdin `$31` sets `$27` then finishes, and a TTY file run uses raw mode.
- [x] 2.2 Add `./internal/keyboard` to the `make test` coverage list. Verify the package is in the Makefile loop.

## 3. Drop the examples runner

- [x] 3.1 Delete `examples/main.go` and `examples/main_test.go`; point `make lorem|scroll|rscroll|hello|ttt` at `go65` and drop `go test ./examples` from `check`. Verify `make help` names those targets and no `package main` remains under `examples/`.
- [x] 3.2 Document `go65 examples/ttt.asm` in the README Run section and AGENTS example line; omit `go run ./examples`. Verify those strings.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, and `make bdd` and verify they pass.
