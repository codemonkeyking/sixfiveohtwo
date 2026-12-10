# Proposal

## Why

`go65 examples/ttt.asm` cannot play: launch exits on RDKEY pause, and only `examples/main.go` waits for keys and fills `$27`. A second launch program is leftover now that `go65` already runs the other demos.

## What Changes

- Add a keyboard device that turns a host key into the kernal latch (`$27` with bit 7 set), using the existing RDKEY pause instead of a background poke while the CPU runs.
- **BREAKING:** `go65` with `.asm` files resumes on RDKEY pause (TTY raw stdin, skip CR/LF) until RTS/unknown/EOF/Ctrl+C; it still exits when the program completes.
- Delete `examples/main.go` and `examples/main_test.go`. Point `make lorem|scroll|rscroll|hello|ttt` at `go65` and those `.asm` files.

## Capabilities

### New Capabilities

- `keyboard-device`: host keys become the kernal latch at `$27` (bit 7 set); CR/LF are ignored; no fill when no key is ready.

### Modified Capabilities

- `go-host`: `.asm` launch treats RDKEY pause as wait-for-key, not program complete.
- `project-readme`: document `go65 examples/ttt.asm`; drop `go run ./examples`.

## Impact

`internal/keyboard` (or equivalent), `cmd/go65` pause loop, `internal/tty` raw mode on TTY file runs, Makefile/README/AGENTS, delete `./examples` Go package. Keep `computer.FillKey` / `$FD0C` pause. No new module dependency. Processor does not import the keyboard package.
