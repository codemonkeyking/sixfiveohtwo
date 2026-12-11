# Tasks

## 1. Life example

- [x] 1.1 Add `examples/life.asm` at `$0C00`: `$26=$00`, CLS, SETPAL slots 1–15 as a dim-green to bright-yellow ramp. Verify the source has `* = $0C00`, `JSR $FFE7`, and `JSR $FFDE`.
- [x] 1.2 Seed a classic Gosper glider gun as (col, row) pairs near column 1 and row 5, write live `'O'` and fg 1 onto the glyph/color planes, leave dead cells as `$20` / packed `$00`. Verify the source contains `O` and a gun table ended by `$FF`.
- [x] 1.3 Step B3/S23 into `$2000`/`$2800` without wrapping edges, copy back, increment fg health for survivors (cap 15), births fg 1, deaths `$00`. BRK each generation; `LDA $27` / RTS when set. Verify `BRK`, `$27`, and neighbor logic that does not wrap.

## 2. Docs and make

- [x] 2.1 Add `make life`, README layout/run notes, and a `docs/kernal.md` one-liner. Verify those names `examples/life.asm`.

## 3. Integration

- [x] 3.1 Run `make test`, `make lint`, and `make bdd` and verify they pass.
