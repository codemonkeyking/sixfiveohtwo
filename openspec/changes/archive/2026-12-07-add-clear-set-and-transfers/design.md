# Design

## Context

See proposal.md Why. Behavior is the delta specs. `cpu/flags.js` has CLC/SEC/CLV. `loadRegister` already sets N/Z for A, X, and Y. `createCpu` has no `d` or `i`. ADR 0018 left decimal unimplemented.

## Goals / Non-Goals

**Goals:**
- Boolean `d` and `i` on processor state
- Flag opcodes in `cpu/flags.js`; transfers in `cpu/registers.js` via `loadRegister` except TXS

**Non-Goals:**
- Decimal ADC/SBC
- PHP/PLP packing of P
- BRK or IRQ honoring I
- RESET-pin semantics (hardware sets I)
- Changing `formatState`

## Decisions

### Simulator reset leaves D and I clear

Matches C, N, Z, and V on `createCpu`. Alternative: I set like the RESET pin — rejected; this object is a clean session, not a 6502 reset vector.

### SED does not change ADC

`adc`/`sbc` ignore `cpu.d`. Alternative: implement BCD now — out of proposal scope. Tests assert `$F8 $69 $01` on A=$09 yields $0A.

### TXS does not call `loadRegister`

TXS writes `cpu.s = cpu.x & 0xff` only. TAX/TAY/TXA/TYA/TSX use `loadRegister`. Alternative: a transfer helper that optionally skips flags — two call sites, not worth it.

### ADR 0019

Records D/I on `createCpu`, binary ADC while D is set, and `formatState` omitting D and I.

## Risks / Trade-offs

- [SED silently enables BCD later without tests] → Pin binary ADC after SED in unit tests.
- [TXS accidentally sets N/Z] → Test TAX $80 sets N; TXS $80 leaves N from A.

## Migration Plan

Ship with `npm test`, lint, BDD, and audit. Rollback is the previous `main`.

## Open Questions

None.
