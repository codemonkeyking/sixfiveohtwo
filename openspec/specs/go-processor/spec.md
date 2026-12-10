# go-processor Specification

## Purpose

Gives Go callers a public NMOS 6502 processor that matches the Node contract: one import surface, 64KiB wrap, legal opcodes, and rejected undocumented encodings.

## Requirements

### Requirement: Go callers import the processor package
Go session, monitor, and tests MUST create a processor and execute bytes through the public `cpu` package. Instruction-family packages MUST NOT be that entry point.

#### Scenario: Public operations
- **WHEN** a Go test creates a processor and executes hex bytes `A9 42`
- **THEN** it imports only the public processor package
- **AND** the accumulator is `$42`

### Requirement: Unimplemented encodings leave state unchanged
Executing a byte that is not a documented NMOS 6502 opcode MUST fail and MUST NOT change registers, flags, memory, program counter, or cycle total.

#### Scenario: Unknown opcode
- **GIVEN** a reset Go processor
- **WHEN** execute is given an unimplemented opcode
- **THEN** it reports an error that includes that byte
- **AND** the processor is unchanged

### Requirement: Legal NMOS opcodes execute
Every official MOS NMOS 6502 documented opcode MUST execute on the Go processor. 65C02 extensions MUST NOT be treated as implemented.

#### Scenario: Legal set size
- **WHEN** the frozen legal NMOS set is counted on the Go processor
- **THEN** it has 151 opcodes
- **AND** each of those opcodes executes
