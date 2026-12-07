# Proposal

## Why

Zero-page LDA/STA cannot reach the rest of the 64KiB map. Without ADC and SBC, overflow stays test-seeded and programs cannot add or subtract with carry.

## What Changes

- Execute absolute `LDA` (`$AD`) and `STA` (`$8D`): three bytes, little-endian address, four cycles.
- Execute `ADC` immediate (`$69`), zero page (`$65`), and absolute (`$6D`) in binary mode: A + M + C, with C, V, N, and Z from the 8-bit sum.
- Execute `SBC` immediate (`$E9`), zero page (`$E5`), and absolute (`$ED`) in binary mode: A − M − (1−C), same flags as 6502 borrow arithmetic.
- Decode and GO fetch a 16-bit operand for three-byte instructions. Incomplete encodings (one or two bytes of a three-byte opcode) throw and leave state unchanged.

## Capabilities

### New Capabilities

- `absolute-load-store`: LDA/STA of a 16-bit little-endian address.
- `add-subtract`: Binary ADC and SBC in immediate, zero-page, and absolute modes.

### Modified Capabilities

- `instruction-cycles`: Absolute LDA/STA and ADC/SBC cycle costs; incomplete three-byte encodings add no cycles.
- `hex-monitor`: GO of a deposited three-byte instruction (absolute LDA then RTS) so the operand fetch is not executeBytes-only.

## Impact

- `cpu.js`: 3-byte decode, GO operand fetch, LDA/STA abs, ADC/SBC helpers that set `cpu.v`.
- Unit tests for flags (including V), wrap of the stored instruction bytes, and missing operands.
- ADR for absolute addressing and binary ADC/SBC (no decimal; D does not exist).
- No indexed modes, unofficial SBC `$EB`, SED/CLD, or printing C/V on `R`.
