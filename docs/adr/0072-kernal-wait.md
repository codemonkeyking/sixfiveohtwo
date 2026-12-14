# 72. Kernal WAIT counts cycles in jiffies

Date: 2026-12-14

## Status

Accepted

## Context

Programs that move in real time, such as a C snake game, need to pace themselves. The kernal had no delay. `k_frame()` (BRK) shows the page and lets the host catch the clock up, but it never waits. A busy loop in each program would tie its speed to its own code, and C loops depend on what cc65 emits. The clock already turns cycles into wall time ([ADR 0005](0005-track-instruction-cycles.md)), so a routine with a known cycle cost is a known delay.

## Decision

- **WAIT at `$FCA8`**, the Apple ][ address. A = number of jiffies. One jiffy is 17050 cycles, which is 1/60 s at the default 1,023,000 Hz.
- It takes at least 17050 · A cycles and at most 64 more, counting from the JSR through the RTS. A = 0 returns at once instead of meaning 256.
- It keeps X, Y, and all of `$00`–`$FF`, returns with A = 0, and uses only the stack. C state at `$C0`–`$FF` and kernal scratch are untouched.
- It does not show the page or latch keys. A program that must react mid-delay calls `k_frame()` between short waits.
- Loops are counted from the cycle table ([ADR 0048](0048-masswerk-nmos-cycles.md)) and stay inside page `$FC`, so no branch pays a page-cross cycle. A test pins that.
- `KWAIT` in `include/kernal.asm`, and `k_wait(jiffies)` in `include/go65.h`.

## Consequences

- Speed follows `-hz`, as every other cycle cost does.
- The delay is a busy loop. That costs nothing on a single-program machine.
- The kernal has 26 entry points.
