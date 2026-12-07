# Design

## Context

See proposal.md for why CMP and BEQ/BNE come together. Opcodes are a `Map` of handlers. `applyInstruction` always adds `row.cycles` and, unless `flow`, sets `pc` to `pc + row.bytes`. RTS already uses `flow`. There is no carry flag. `formatState` prints A, N, Z, PC, CYC.

## Goals / Non-Goals

**Goals:**

- Share CMP and branch handlers between `executeBytes` and `runFromMemory`.
- Charge extra branch cycles in the handler, not by mutating the opcode table.
- Record carry on the public CPU object in an ADR without changing the `R` line.

**Non-Goals:**

- BCC, BCS, BMI, BPL, JMP, JSR.
- CMP absolute or indirect.
- Printing `C` on `formatState`.
- Decimal mode.

## Decisions

### Carry `cpu.c`, reset clear

CMP needs unsigned carry. Reset `c` to `false`. Alternative: omit C and only set Z — rejected because that is not CMP. Alternative: print C on `R` — deferred, same as `S`.

### CMP is subtract-without-store

`result = (a - m) & 0xff`. `z` if result is 0. `n` from bit 7 of result. `c` if `a >= m` as unsigned bytes. A and memory stay put. `$C9` 2 bytes, 2 cycles. `$C5` 2 bytes, 3 cycles, `m = memory[operand]`.

### Branches are `flow` and set PC themselves

`$F0` and `$D0` are 2-byte `flow` opcodes. At execute time `cpu.pc` is still the opcode address. `next = (pc + 2) & 0xffff`. Signed offset: if operand >= 0x80 then `offset = operand - 256`, else `offset = operand`. `target = (next + offset) & 0xffff`. Taken (BEQ and z, or BNE and !z): `pc = target`, add 1 cycle, add 1 more if `(next >> 8) !== (target >> 8)`. Not taken: `pc = next`. `row.cycles` is 2. Alternative: return extra cycles from execute — unnecessary if the handler can add to `cpu.cycles`.

### Page of `next`, not of the opcode

6502 extra cycle is when the *destination* is in a different page than the instruction after the branch. Use `next` vs `target`. Alternative: compare opcode address page — wrong at `$00FD` + `$01` (opcode page 0, next `$00FF`, target `$0100`).

### ADR 0011

Carry flag, relative PC, and variable branch cycles are public API. List it in `docs/adr/README.md` and `AGENTS.md`.

## Risks / Trade-offs

- [Taken branch to the resume address] → GO can stop as if RTS; a program that BEQ to the pre-GO PC looks like a return. Acceptable until a real JSR exists.
- [Infinite taken branch] → Existing 65536-instruction GO cap throws.
- [Carry exists but `R` hides it] → Tests inspect `cpu.c` directly.

## Migration Plan

Register the four opcodes and `cpu.c` in one change. Existing LDA/STA/RTS/BRK paths stay fixed-cycle non-CMP. Rollback is the previous `main`.

## Open Questions

None.
