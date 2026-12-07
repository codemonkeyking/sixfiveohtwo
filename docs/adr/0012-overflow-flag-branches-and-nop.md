# 12. Overflow, remaining flag branches, and NOP

Date: 2026-12-06

## Status

Accepted

## Context

Carry and Z already drive CMP, BEQ, and BNE. Programs also need overflow, N, and carry branches, plus CLC/SEC/CLV and a pad byte. `$EA` had been the unimplemented-opcode example.

## Decision

`createCpu` includes overflow `v`, reset clear. `CLC` (`$18`), `SEC` (`$38`), `CLV` (`$B8`), and `NOP` (`$EA`) are 1 byte and 2 cycles. BCC (`$90`), BCS (`$B0`), BMI (`$30`), BPL (`$10`), BVC (`$50`), and BVS (`$70`) reuse the relative helper and 2/3/4 cycle rule from BEQ. Tests and GO unknown-opcode examples use `$02` instead of `$EA`. `formatState` still omits C and V.

## Consequences

- Tests inspect `cpu.v` and `cpu.c` directly. `R` does not show them.
- Nothing in this change sets overflow except a test seeding `cpu.v`.
- Depositing `$EA` in a GO listing is a NOP, not a stop.
