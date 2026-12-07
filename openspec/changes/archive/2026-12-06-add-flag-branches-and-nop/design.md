# Design

## Context

See proposal.md for why the remaining flag branches, CLC/SEC/CLV, and NOP belong together. `branch(cpu, operand, taken)` already implements relative PC and extra cycles. `$EA` is the unknown-opcode example in unit tests, monitor tests, Cucumber, and two specs. Overflow does not exist. `formatState` still omits C.

## Goals / Non-Goals

**Goals:**

- Reuse `branch()` for BCC, BCS, BMI, BPL, BVC, and BVS.
- Register CLC, SEC, CLV, and NOP as 1-byte, 2-cycle rows (NOP and flag ops are not `flow`).
- Replace `$EA` unknown-opcode fixtures with `$02` in the same change that implements NOP.

**Non-Goals:**

- ADC/SBC/BIT (nothing implemented here *sets* V).
- SED/CLD, SEI/CLI, PHP/PLP.
- Printing C or V on `R`.
- Unofficial NOPs.

## Decisions

### Overflow `cpu.v`, reset clear

BVC/BVS and CLV need it. Tests seed `cpu.v = true` for BVS and CLV. Alternative: BIT `$24` to set V from memory — out of scope.

### Flag ops and NOP are 1-byte, 2 cycles, not flow

`applyInstruction` already bumps PC by `row.bytes` when `flow` is false. CLC/SEC/CLV/NOP execute only the flag/no-op. Alternative: treat them as flow and set PC in the handler — rejected as extra code.

### New relatives call existing `branch`

`$90` `!cpu.c`, `$B0` `cpu.c`, `$30` `cpu.n`, `$10` `!cpu.n`, `$50` `!cpu.v`, `$70` `cpu.v`. Missing operand uses the same decode error as BEQ.

### Unknown opcode example becomes `$02`

`$02` stays unimplemented (6502 JAM). Update `test/cpu.test.js`, `test/monitor.test.js`, `features/hex-monitor.feature`, and the two spec deltas. Examine of `$EA` at `$C000` can stay; that is a memory byte, not an execute.

### ADR 0012

Overflow, CLC/SEC/CLV, NOP as `$EA`, and the `$02` unknown-opcode example.

## Risks / Trade-offs

- [GO of LDA + `$EA` + RTS used to stop] → It will now execute NOP and continue; specs and tests must move to `$02` in this change.
- [V never set by an instruction] → BVS is only useful after a test or a later ADC; document in the ADR.

## Migration Plan

Ship flags, branches, NOP, and fixture updates together so `npm test` and `test:bdd` never see `$EA` as unimplemented. Rollback is the previous `main`.

## Open Questions

None.
