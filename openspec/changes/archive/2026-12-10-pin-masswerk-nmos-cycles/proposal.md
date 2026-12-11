# Proposal

## Why

Instruction `CYC` already matches the documented NMOS 6502 costs on [masswerk’s instruction set](https://www.masswerk.at/6502/6502_instruction_set.html) for the legal opcodes we execute, including page-cross `*` extras and branch `**` extras. That match is scattered across opcode rows and family tests, so a later edit can drift without a single table that names the reference.

## What Changes

- Treat the masswerk NMOS cycle columns (base, `*` page cross on indexed reads, `**` taken/page on relative branches) as the source of truth for legal opcodes.
- Add a table-driven test that every registered legal opcode’s base `Cycles` and extra-on-cross behavior match that table.
- Document that `CYC` is the sum of those instruction costs, not a per-pin bus trace; BRK still bills 7 without running the interrupt sequence; 65C02 extras (including JMP indirect page-cross +1) stay unimplemented.
- Name the masswerk page in the README as the cycle reference. Write an ADR for pinning that table.

## Capabilities

### New Capabilities

- (none)

### Modified Capabilities

- `instruction-cycles`: all 151 legal NMOS opcodes charge masswerk NMOS cycle costs, including `*` and `**`.
- `project-readme`: README names the masswerk NMOS cycle table as the reference.

## Impact

`internal/cpu` tests (a frozen cycle table next to the processor). Opcode `Cycles` rows only if a mismatch is found. README, ADR index. No kernal, clock Hertz, or 65C02 work.
