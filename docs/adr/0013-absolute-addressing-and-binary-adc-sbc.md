# 13. Absolute addressing and binary ADC/SBC

Date: 2026-12-06

## Status

Accepted

## Context

LDA/STA only reached the zero page. Overflow existed for BVC/BVS but no instruction set it. `decode` and GO passed only the byte after the opcode.

## Decision

Three-byte instructions take a little-endian 16-bit operand from `pc+1`/`pc+2`, wrapping at 16 bits, in both `executeBytes` and `runFromMemory`. `LDA` (`$AD`) and `STA` (`$8D`) use that address and cost 4 cycles. `ADC` (`$69`, `$65`, `$6D`) and `SBC` (`$E9`, `$E5`, `$ED`) use binary 6502 arithmetic: ADC is A + M + C; SBC is ADC of inverted M. Decimal mode is deferred until D exists. `formatState` still omits C and V.

## Consequences

- Tests inspect `cpu.c` and `cpu.v` directly. `R` does not show them.
- GO of a deposited absolute instruction fetches both operand bytes.
- SED/CLD and indexed addressing remain unimplemented.
