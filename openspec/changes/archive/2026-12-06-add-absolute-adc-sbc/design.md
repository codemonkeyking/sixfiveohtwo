# Design

## Context

See proposal.md for why absolute LDA/STA and ADC/SBC belong together. `decode` and `runFromMemory` currently pass only `memory[pc+1]` as the operand. `loadAccumulator` already updates N and Z. `cpu.v` exists but no instruction sets it. There is no decimal flag.

## Goals / Non-Goals

**Goals:**

- Treat `row.bytes === 3` as little-endian lo/hi in both `executeBytes` and GO.
- One `adc(cpu, m)` and one `sbc(cpu, m)` used by immediate, zero-page, and absolute rows.
- Absolute LDA/STA reuse `loadAccumulator` / a store of `cpu.a`.

**Non-Goals:**

- Indexed, indirect, or unofficial encodings.
- Decimal ADC/SBC (no D; SED/CLD stay unimplemented).
- Printing C or V on `R`.

## Decisions

### Operand is 8-bit or 16-bit from `row.bytes`

In `decode`, if `row.bytes >= 3`, `operand = copies[1] | (copies[2] << 8)`; if `row.bytes === 2`, `operand = copies[1]`. `runFromMemory` uses the same rule from `cpu.memory` at `pc+1` and `pc+2` with 16-bit wrap. Two-byte handlers still see an 8-bit value. Alternative: pass the copies array into every execute — more churn for existing opcodes.

### Binary ADC/SBC

`adc`: `sum = cpu.a + m + (cpu.c ? 1 : 0)`; `cpu.c = sum > 0xff`; `result = sum & 0xff`; `cpu.v = ((cpu.a ^ result) & (m ^ result) & 0x80) !== 0`; then set A, N, Z from `result`.

`sbc`: same as `adc(cpu, (~m) & 0xff)` (6502 borrow: C set means no borrow). Alternative: a separate subtract formula — equivalent, more code.

### Absolute LDA/STA

`$AD`: `loadAccumulator(cpu, cpu.memory[operand & 0xffff])`. `$8D`: `cpu.memory[operand & 0xffff] = cpu.a`. Four cycles, three bytes, not `flow`.

### ADR 0013

Absolute 3-byte fetch, binary ADC/SBC, and that decimal is deferred until D exists.

## Risks / Trade-offs

- [GO of `$AD` with a 1-byte operand fetch would load the wrong address] → Update `runFromMemory` in the same change as decode; cover with the hex-monitor GO scenario.
- [SBC with C clear is easy to get wrong] → Spec the `$00 − $00` borrow case and the `$80 − $01` overflow case in unit tests.

## Migration Plan

Ship decode, GO fetch, LDA/STA abs, and ADC/SBC together. Rollback is the previous `main`.

## Open Questions

None.
