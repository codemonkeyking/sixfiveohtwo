# opcode-coverage Specification

## Purpose

The simulator executes the documented NMOS 6502 legal opcode set and leaves undocumented encodings unimplemented.

## Requirements

### Requirement: Legal NMOS opcodes execute
Every official MOS NMOS 6502 documented opcode MUST execute. On the NMOS processor, which is the machine's, 65C02 extensions and undocumented encodings MUST NOT be treated as implemented.

#### Scenario: Legal set size
- **WHEN** the frozen legal NMOS set is counted
- **THEN** it has 151 opcodes
- **AND** each of those opcodes executes

#### Scenario: Undocumented encodings
- **WHEN** a byte is not a documented NMOS 6502 opcode
- **THEN** executing it on the NMOS processor is rejected as unimplemented
