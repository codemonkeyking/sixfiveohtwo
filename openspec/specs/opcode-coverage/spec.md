# opcode-coverage Specification

## Purpose

Readers can see every official MOS 6502 opcode the simulator does not execute, grouped so a later change can pick work without reconstructing the NMOS map.

## Requirements

### Requirement: Missing official opcodes are catalogued
The project MUST publish a readable document of every official MOS 6502 documented opcode that `cpu.js` does not execute. The catalog MUST use the NMOS 6502 legal set only, MUST exclude 65C02 extensions and undocumented opcodes, MUST group remaining opcodes by mnemonic with hex opcode and addressing mode, and MUST list currently implemented official opcodes so the remainder can be checked.

#### Scenario: A mnemonic with no handler
- **WHEN** no opcode of an official NMOS mnemonic is implemented
- **THEN** the document lists that mnemonic and every legal opcode for it

#### Scenario: A mnemonic with some addressing modes
- **WHEN** some official opcodes of a mnemonic are implemented and others are not
- **THEN** the document lists only the unimplemented opcodes for that mnemonic

#### Scenario: Undocumented encodings
- **WHEN** a byte is not a documented NMOS 6502 opcode
- **THEN** the document does not list that byte as missing 6502 coverage
