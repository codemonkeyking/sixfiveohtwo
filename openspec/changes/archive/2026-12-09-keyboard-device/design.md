# Design

## Context

See proposal.md. Display is an output device (`OnStore` → dirty → `Flush`). RDKEY already pauses at `$FD0C` when `$27` is empty; `computer.FillKey` writes `key | $80`. `examples/main.go` `playTtt` is that loop plus `tty.Raw`. `go65` currently treats `pause` as stop and exits.

## Goals / Non-Goals

**Goals:**

- Keyboard device owns latch writes; `go65` owns pause/resume; ttt runs via `go65 examples/ttt.asm`.
- Drop the `./examples` Go main package.

**Non-Goals:**

- Changing kernal RDKEY or `$ttt.asm`.
- Background goroutine filling `$27` while the CPU executes.
- A graphical window or extra module.
- Covering `./examples` in `make test` after the package is gone.

## Decisions

1. **Pause-and-fill, not a live latch poke.** Display watches CPU stores. Keyboard is the inverse at the existing host pause: wait for a key, `FillKey`, resume. Alternative: write `$27` from a reader thread and let RDKEY see a hot latch — races the clock, needs polling, and duplicates `HostPause`. Alternative: copy `playTtt` into `cmd/go65` with no package — rejected so tests can fill `$27` without a session.

2. **`internal/keyboard` next to `internal/display`.** `Read` skips CR/LF; `Fill(cpu)` uses `computer.FillKey` or writes `$27` the same way. CPU still does not import keyboard. Alternative: fold into `display` — wrong direction (output vs input).

3. **TTY raw on file runs.** Digits `1`–`9` must not wait for Enter. Reuse `internal/tty`. Restore on exit. Alternative: line-buffered stdin — ttt would need Return after every cell.

4. **Delete `examples/main.go`.** Makefile targets become `go run ./cmd/go65 examples/<name>.asm`. `make check` drops `go test ./examples`. Keep the `.asm` files.

## Risks / Trade-offs

- [Non-TTY `go65 ttt.asm` blocks on stdin] → Same as monitor; tests inject an `io.Reader`.
- [Ctrl+C during pause vs clock] → Treat `$03` and Read EOF as launch complete, no monitor.
- [YIELD pauses] → File run only resumes RDKEY; other pause reasons stay errors or exit as today.

## Migration Plan

Ship on `main`. Rollback is restore `examples/main.go` and the `pause` break in `go65`.

## Open Questions

None.
