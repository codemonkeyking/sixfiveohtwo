# 54. Kernal UDIV, SDIV, USQRT, and FOVAL

Date: 2026-12-12

## Status

Accepted

## Context

Gravity demos need divide and square-root. TEXT occupies `$FFC0`, so only three JMP stubs remain after SMUL `$FFB3`. A filled blob must stay visible after BCLS; one HPLOT pixel is not enough. UMUL’s unrolled body left no room for FOVAL before `$FFB0`.

## Decision

UDIV (`$FFB6`) is restoring 32÷16 into `$04`/`$05` (remainder `$06`/`$07`); carry marks a zero divisor. SDIV (`$FFB9`) takes absolute values, JSRs UDIV, and restores sign. USQRT (`$FFBC`) is an 8-bit binary-search integer square-root of `$00`/`$01`. FOVAL (`$FF00`) fills a clipped `(2·rx+1)` by `(2·ry+1)` box via HPLOT so Sun/Earth/Jupiter stay visible. UMUL is a 16-pass loop packed with SMUL, UDIV, and FOVAL before `$FF00` so the new stubs fit in `$FFB6`–`$FFBC`.

## Consequences

- `$18`/`$19`/`$1A` are FOVAL radii.
- Equal FOVAL radii cover the disk of that radius (the box contains the disk).
- `examples/orbits.asm` BRKs each frame; KEYLAT JSRs TEXT and RTS.
- Mandel still JSRs SMUL; SMUL’s body follows UMUL rather than a fixed `$FE80` org.
