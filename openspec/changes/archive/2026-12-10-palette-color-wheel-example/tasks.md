# Tasks

## 1. Keyboard TryFill

- [x] 1.1 Add `TryRead` on the window source (`select` default on the key chan) and `TryFill` on the keyboard device that fills `$27` only when a key is already ready. Verify tests for a queued `$31`, empty queue, and Ctrl+C.

## 2. go65 BRK peek

- [x] 2.1 On file-run BRK, after Flush, call `TryFill` and exit on Ctrl+C/closed source the same way as RDKEY. Verify a tiny program that BRKs then reads `$27` sees `$B1` from a fake window key and keeps `$00` when none is queued.

## 3. Wheel example

- [x] 3.1 Add `examples/wheel.asm`: `$26=$00`, CLS, SETPAL slot 0 from a wrapping RGB table, BRK, `LDA $27` / `BNE` / loop / RTS. Verify the source has `JSR $FFDE`, packed `$00`, and `$27`.
- [x] 3.2 Add `make wheel`, README layout/run notes, and `docs/kernal.md` one-liner. Verify those names `examples/wheel.asm`.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, and `make bdd` and verify they pass.
