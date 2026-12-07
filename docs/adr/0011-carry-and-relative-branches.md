# 11. Carry flag and relative branches

Date: 2026-12-06

## Status

Accepted

## Context

CMP needs unsigned carry. BEQ and BNE need a signed relative program-counter update and extra cycles when taken or when the target is in a different page from the instruction after the branch. `formatState` already omits the stack pointer.

## Decision

`createCpu` includes carry `c`, reset clear. CMP (`$C9`, `$C5`) sets `c`, `n`, and `z` from `A - M` without storing. BEQ (`$F0`) and BNE (`$D0`) are 2-byte `flow` opcodes: the signed operand is added to `pc + 2`, wrapping at 16 bits. Not taken costs 2 cycles. Taken costs 3, or 4 when `(next >> 8) !== (target >> 8)`. `formatState` still omits C.

## Consequences

- Tests inspect `cpu.c` directly. `R` does not show carry.
- Other flag branches and BCC/BCS can reuse the same relative helper.
- An infinite taken branch still hits the existing GO instruction cap.
