# Proposal

## Why

The NMOS legal set is otherwise in the simulator, but programs still cannot jump, call subroutines, save or restore P, or return from an interrupt frame. Those eight opcodes are the last documented encodings in `docs/missing-6502-opcodes.md`.

## What Changes

- Execute `JMP` abs `$4C` and ind `$6C` (NMOS page-wrap pointer), `JSR` abs `$20`, implied `PHA` `$48`, `PHP` `$08`, `PLA` `$68`, `PLP` `$28`, and `RTI` `$40`.
- Incomplete encodings throw and leave the processor unchanged.
- Move those opcodes to Implemented and delete empty Missing subsections so the catalog has no remaining official opcodes.
- BRK stays a one-byte GO stop: no stack push, no `$FFFE`/`$FFFF` vector.
- `formatState` still omits S, P, and the flags it already omits.

## Capabilities

### New Capabilities

- `jump`: Absolute and indirect `JMP`.
- `jsr`: Absolute `JSR` with a stacked return address.
- `stack-push-pull`: `PHA`, `PHP`, `PLA`, and `PLP`.
- `rti`: `RTI` restoring P and PC from the stack.

### Modified Capabilities

- `instruction-cycles`: Cycle costs for the eight encodings.
- `processor-modules`: Control owns JMP, JSR, stack push/pull, and RTI.
- `hex-monitor`: GO still returns on RTS after a deposited `JSR`.

## Impact

- `cpu/control.js` and `cpu/helpers.js` (`push`, status pack/unpack). Public CPU API unchanged.
- ADR for PHP/PLP P bits, JMP ($xxFF) wrap, and BRK remaining a monitor stop.
- Unit tests, a short Cucumber walk, and the missing-opcode catalog.
