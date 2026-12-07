# nop Specification

## Purpose

Defines official NOP (`$EA`) as a one-byte pad that advances the program counter and charges cycles without changing registers or flags.

## Requirements

### Requirement: NOP is a one-byte no-operation
`NOP` (`$EA`) MUST be one byte. It MUST NOT change the accumulator, N, Z, carry, overflow, stack pointer, or memory other than storing the opcode at the program counter. It MUST advance the program counter by 1.

#### Scenario: NOP from reset
- **GIVEN** a reset processor
- **WHEN** the processor executes `$EA`
- **THEN** the accumulator is $00
- **AND** the zero flag is clear
- **AND** carry is clear
- **AND** overflow is clear
- **AND** the program counter is $0001
- **AND** memory $0000 is $EA
