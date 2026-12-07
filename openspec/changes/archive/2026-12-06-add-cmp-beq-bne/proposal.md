# Proposal

## Why

GO can run a straight-line load and return, but it cannot yet compare a value and take a different path. CMP plus BEQ and BNE are the smallest 6502 pair that makes a deposited program decide what to do next.

## What Changes

- Execute `CMP` immediate (`$C9`) and `CMP` zero page (`$C5`): leave the accumulator unchanged, set `N`, `Z`, and carry from `A` minus the compared byte.
- Execute `BEQ` (`$F0`) and `BNE` (`$D0`) as relative branches: two bytes, offset from the instruction after the branch, wrapping at 16 bits.
- Charge 2 cycles when a branch is not taken, 3 when it is taken in the same page, and 4 when the target is in a different page. Charge 2 for CMP immediate and 3 for CMP zero page.
- Reset carry is clear. `R` / `formatState` still omit carry, matching the stack pointer.
- Missing operands still leave the processor unchanged.

## Capabilities

### New Capabilities

- `compare`: Compare the accumulator to an immediate or zero-page byte and update `N`, `Z`, and carry without changing A.
- `relative-branch`: Relative `BEQ` and `BNE` from the zero flag, including wrap of the 16-bit program counter.

### Modified Capabilities

- `instruction-cycles`: Add CMP immediate (2), CMP zero page (3), and BEQ/BNE (2/3/4) to the completed-instruction costs.

## Impact

- `cpu.js`: register `$C9`, `$C5`, `$F0`, `$D0`; add `c` on `createCpu`; let branch handlers set PC and extra cycles. Public CPU API grows a carry flag (ADR).
- Unit tests and Cucumber cover equal/less/greater CMP, taken and not-taken branches, page-cross extra cycle, and a GO loop that CMPs then BEQ/BNE to RTS.
- No BCC/BCS, BMI/BPL, CMP absolute, or showing C on the register line.
