# Spec Delta

## MODIFIED Requirements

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
