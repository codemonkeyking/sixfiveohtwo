# 53. Kernal UMUL and SMUL

Date: 2026-12-12

## Status

Accepted

## Context

Mandelbrot and other 16-bit fixed-point programs need a 16×16 → 32 multiply. Putting Q4.12 in the kernal would freeze one fraction size. Jump stubs at `$FFF0` would sit past the `$F800`–`$FFEF` window and next to `$FFFA` vectors.

## Decision

UMUL (`$FFB0`) multiplies unsigned `$00`/`$01` × `$02`/`$03` into `$04`–`$07`. SMUL (`$FFB3`) applies sign-magnitude around UMUL. UMUL’s body is at `$FE00` (two unrolled bits × eight passes, early-out when the remaining multiplier is 0). SMUL’s body is at `$FE80`. Stubs stay inside `$F800`–`$FFEF`. Shift-to-Q-format stays in the caller. Programs that want to skip the JMP may JSR `$FE00` / `$FED0`.

## Consequences

- `$00`–`$09` are clobbered, including the factors.
- `$8000` × n is not a special case beyond 16-bit two’s complement.
- `examples/mandel.asm` JSRs SMUL then `>> 8` plus four RORs for Q4.12, and seeds `z = c`.
- UMUL returns early when the remaining multiplier is zero.
