# 16. Index registers and LDX/LDY/STX/STY

Date: 2026-12-07

## Status

Accepted

## Context

The processor had only the accumulator for load and store. Index registers did not exist, so NMOS LDX, LDY, STX, and STY could not run.

## Decision

`createCpu` includes 8-bit `x` and `y`, both reset `$00`. `LDX` (`$A2`, `$A6`, `$AE`) and `LDY` (`$A0`, `$A4`, `$AC`) load those registers and set N and Z. `STX` (`$86`, `$8E`) and `STY` (`$84`, `$8C`) store them without changing N or Z. Immediate STX/STY are not legal NMOS encodings. Indexed modes stay unimplemented. `formatState` still omits X and Y.

## Consequences

- Tests inspect `cpu.x` and `cpu.y` directly. `R` does not show them.
- Transfers (TAX, TAY, TXA, TYA, TXS, TSX) and indexed addressing remain unimplemented.
