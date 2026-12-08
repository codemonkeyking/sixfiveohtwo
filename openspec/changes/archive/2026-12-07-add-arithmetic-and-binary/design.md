# Design

## Context

See proposal.md Why. Behavior is the delta specs. `cpu/math.js` already has ADC/SBC `#`/zp/abs and CMP `#`/zp using `adc`, `sbc`, and `compare`. Indexed address helpers already live in `cpu/helpers.js`. `createCpu` has no decimal flag.

## Goals / Non-Goals

**Goals:**
- Reuse zp wrap, abs index, and pointer helpers for ALU reads
- RMW writes the same address it reads; abs,X RMW never charges a page-cross extra
- Keep ALU opcodes in `cpu/math.js`

**Non-Goals:**
- Decimal ADC/SBC, D flag, SED/CLD
- JMP, JSR, stack, transfers, interrupt flags
- New decode modules beyond math
- Changing `formatState`

## Decisions

### Keep handlers in `cpu/math.js`

Registers stay load/store. Math already owns ADC/SBC/CMP. Alternative: `cpu/logic.js` and `cpu/shifts.js` — extra merge maps for one family. Rejected.

### Shared read and RMW helpers

A read helper returns `memory[addr]` after the same addressing as LDA (including `absoluteIndexed(..., extraOnCross)`). A RMW helper reads, transforms, writes, and always passes `extraOnCross: false` for abs,X. Alternative: copy address code per opcode — rejected.

### Generalize compare

`compare(cpu, left, value)` updates C/N/Z from `left - value`. CMP passes A; CPX/CPY pass X/Y. Alternative: three functions — rejected.

### BIT is not a load

BIT sets N from memory bit 7, V from bit 6, Z from `(A & M) === 0`. It does not call `loadAccumulator`.

### Catalog and ADR 0018

When a mnemonic has no remaining official opcodes, delete its Missing subsection. ADR 0018 records binary-only ALU, BIT flag sources, and RMW abs,X always 7 cycles.

## Risks / Trade-offs

- [ALU abs,X charged a page-cross extra on RMW] → `extraOnCross` false; tests assert ASL/INC `$20FF+X=1` is CYC=7.
- [BIT cleared A] → Tests with A=$00 and M=$C0 leave A=$00 and set N, V, Z.
- [math.js size] → Factories for the eight LDA-like modes; one execute body per mnemonic.

## Migration Plan

Ship with `npm test`, lint, BDD, and audit. Rollback is the previous `main`.

## Open Questions

None.
