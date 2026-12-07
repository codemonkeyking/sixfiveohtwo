# Proposal

## Why

BEQ and BNE only test Z. Programs also need to test carry, N, and overflow, and to set or clear those flags without a compare. `$EA` is currently treated as unimplemented, so it cannot sit in a deposited listing as a pad.

## What Changes

- Add overflow `V` on the processor, reset clear. `R` / `formatState` still omit C and V, matching the stack pointer.
- Execute `CLC` (`$18`), `SEC` (`$38`), and `CLV` (`$B8`): one byte each, change only the named flag.
- Execute `NOP` (`$EA`): one byte, no register or flag change besides PC and cycles.
- Execute relative `BCC` (`$90`), `BCS` (`$B0`), `BMI` (`$30`), `BPL` (`$10`), `BVC` (`$50`), `BVS` (`$70`) with the same target and 2/3/4 cycle rules as BEQ/BNE.
- **BREAKING** for tests and specs that used `$EA` as the unimplemented opcode: unknown-opcode examples move to `$02`.

## Capabilities

### New Capabilities

- `status-flags`: Overflow flag plus CLC, SEC, and CLV.
- `nop`: Official NOP encoding `$EA` as a one-byte no-operation.

### Modified Capabilities

- `relative-branch`: Add BCC, BCS, BMI, BPL, BVC, and BVS; extend missing-operand reject to those opcodes.
- `instruction-cycles`: Add 2-cycle flag/NOP costs and the same branch costs for the new relatives; change the unimplemented-opcode example from `$EA` to `$02`.
- `hex-monitor`: GO unknown-opcode scenario uses `$02` instead of `$EA`.

## Impact

- `cpu.js`: `cpu.v`, six branch handlers reusing `branch()`, CLC/SEC/CLV/NOP rows.
- Unit tests, Cucumber GO unknown-opcode, and monitor tests that treated `$EA` as unimplemented.
- ADR for overflow and for `$EA` becoming a real instruction.
- No ADC/SBC (so nothing in this change *sets* V except a test seeding `cpu.v`), BIT, SED/CLD, SEI/CLI, or printing C/V on `R`.
