# processor Specification

## Purpose

Gives callers a public NMOS 6502 processor: one entry point, 64KiB wrap, legal opcodes, and rejected undocumented encodings.

## Requirements

### Requirement: Callers use the processor crate
The session, the monitor and the tests MUST create a processor and execute bytes through the public crate `cpu`. Instruction-family modules MUST NOT be that entry point.

#### Scenario: Public operations
- **WHEN** a test creates a processor and executes hex bytes `A9 42`
- **THEN** it uses only the public processor crate
- **AND** the accumulator is `$42`

### Requirement: Unimplemented encodings leave state unchanged
Executing a byte that the processor does not implement MUST fail and MUST NOT change registers, flags, memory, program counter, or cycle total. For the NMOS processor, that is every byte that is not a documented NMOS 6502 opcode.

#### Scenario: Unknown opcode
- **GIVEN** a reset processor
- **WHEN** execute is given an unimplemented opcode
- **THEN** it reports an error that includes that byte
- **AND** the processor is unchanged

### Requirement: Legal NMOS opcodes execute
Every official MOS NMOS 6502 documented opcode MUST execute on the processor. Unless a caller asks for a 65C02, 65C02 extensions MUST NOT be treated as implemented.

#### Scenario: Legal set size
- **WHEN** the frozen legal NMOS set is counted on the processor
- **THEN** it has 151 opcodes
- **AND** each of those opcodes executes

### Requirement: The processor passes the functional test
Klaus Dormann's 6502 functional test MUST reach its success address, decimal tests included. `make functional` MUST fetch the test and fail if it is missing.

#### Scenario: Functional test
- **WHEN** `make functional` runs
- **THEN** the processor stops at `$3469`
