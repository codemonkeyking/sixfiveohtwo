# Tasks

## 1. Runtime

- [x] 1.1 Add `_k_hchar` to `lib/go65/kernal.s` (export, `KHCHAR` equate, wrapper like `_k_hline`)
- [x] 1.2 Declare `k_hchar`, `HCHINK`, `HCHBACK`, `HCHFLAG`, RTC names (`RTCSNAP`, `RTCYEARL`..`RTCSEC`) and the bank constants in `include/go65.h`
- [x] 1.3 Add an `internal/cc` test that a C program using `k_hchar` and `RTCSNAP` compiles, links, and draws a glyph

## 1b. Kernal LINE

- [x] 1b.1 Add LINE at `$FFF6` (body `$EE00`), `KLINE` and `LINEX1`/`LINEY1` in `include/kernal.asm`, `_k_line` and `k_line`, tests in `internal/computer/line_test.go`, and ADR 0076
- [x] 1b.2 Use `k_line` in `clock.c` and drop its own line routine

## 2. Clock

- [x] 2.1 Write `examples/bin/clock.c` with a header comment, the sine table, `line`, and the face and ticks on page 2
- [x] 2.2 Add the frame loop: snapshot, redraw on a new second, hands, digital line, `k_frame`, key quit
- [x] 2.3 Add an `internal/cc` test that `examples/bin/clock.c` compiles and links for the go65 target

## 3. Behavior

- [x] 3.1 Write `features/clock.feature` from `specs/analog-clock/spec.md`: opening face, three o'clock hands, the digital line, and quit. Reuse the real-time-clock host-time step

## 4. Docs

- [x] 4.1 Add `clock` to `docs/c.md` (Running, `k_hchar`, RTC names) and the README examples list
- [x] 4.2 Update the deck `examples` and `next` slides
- [x] 4.3 No ADR: the runtime change is one wrapper and header names, noted in the `c-runtime` spec

## 5. Integration

- [x] 5.1 Run `make test`, `make lint`, and `make bdd`, and fix any failures
