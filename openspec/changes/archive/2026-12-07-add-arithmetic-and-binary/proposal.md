# Proposal

## Why

ADC, SBC, and CMP exist only in immediate, zero page, and (for ADC/SBC) absolute. AND, ORA, EOR, BIT, shifts, rotates, increment, decrement, CPX, and CPY are missing entirely, so programs cannot mask, count, or compare X/Y.

## What Changes

- Execute remaining NMOS modes of `ADC`, `SBC`, and `CMP` (zp,X; abs,X/Y; `(ind,X)`; `(ind),Y`; plus CMP abs).
- Execute all official NMOS encodings of `AND`, `ORA`, `EOR`, and `BIT`.
- Execute all official NMOS encodings of `ASL`, `LSR`, `ROL`, and `ROR` (accumulator and memory).
- Execute `INC`/`DEC` (zp, zp,X, abs, abs,X) and implied `INX`/`INY`/`DEX`/`DEY`.
- Execute `CPX`/`CPY` in `#`, zp, and abs.
- Incomplete encodings throw and leave the processor unchanged.
- Move those opcodes to Implemented; delete empty Missing subsections.
- Binary arithmetic only. Decimal mode and `SED`/`CLD` stay out of scope.

## Capabilities

### New Capabilities

- `bitwise-logic`: AND, ORA, EOR, and BIT.
- `shift-rotate`: ASL, LSR, ROL, and ROR.
- `increment-decrement`: INC, DEC, INX, INY, DEX, and DEY.

### Modified Capabilities

- `add-subtract`: Remaining ADC and SBC addressing modes.
- `compare`: Remaining CMP modes plus CPX and CPY.
- `instruction-cycles`: Cycle costs, including page-cross extras on ALU reads and fixed RMW abs,X costs.
- `processor-modules`: Math module owns logic, shifts, increment, and index compares.

## Impact

- `cpu/math.js` and helpers in `cpu/helpers.js`. Reuse existing zp/abs/indirect address helpers.
- ADR for RMW cycle rules and BIT flag sources.
- Unit tests, short Cucumber walks, and the missing-opcode catalog.
- `formatState` still omits X, Y, C, V, and S. No decimal flag.
