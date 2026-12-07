# compare Specification

## Purpose

Compares the accumulator to a byte and updates N, Z, and carry so later branches can test equality and unsigned order.

## Requirements

### Requirement: A reset processor has carry clear
A newly created processor MUST report carry as clear.

#### Scenario: Reset carry
- **WHEN** a processor is created
- **THEN** carry is clear

### Requirement: CMP immediate compares A to the operand
`CMP` immediate (`$C9`) MUST be two bytes. It MUST NOT change the accumulator. It MUST set Z when A equals the operand, set carry when A is greater than or equal to the operand as unsigned 8-bit values, and set N from bit 7 of the 8-bit difference A minus the operand. It MUST advance the program counter by 2.

#### Scenario: Equal sets Z and carry
- **GIVEN** the accumulator is $42
- **WHEN** the processor executes `$C9 $42`
- **THEN** the accumulator is $42
- **AND** the zero flag is set
- **AND** carry is set
- **AND** the negative flag is clear
- **AND** the program counter is $0002

#### Scenario: Greater than sets carry and clears Z
- **GIVEN** the accumulator is $42
- **WHEN** the processor executes `$C9 $01`
- **THEN** the accumulator is $42
- **AND** carry is set
- **AND** the zero flag is clear
- **AND** the negative flag is clear

#### Scenario: Less than clears carry
- **GIVEN** the accumulator is $01
- **WHEN** the processor executes `$C9 $02`
- **THEN** the accumulator is $01
- **AND** carry is clear
- **AND** the zero flag is clear
- **AND** the negative flag is set

### Requirement: CMP zero page compares A to a memory byte
`CMP` zero page (`$C5`) MUST be two bytes. It MUST compare A to the byte at the zero-page address in the operand, using the same N, Z, and carry rules as immediate CMP. It MUST NOT change that memory byte or the accumulator.

#### Scenario: Zero-page equal
- **GIVEN** the accumulator is $42
- **AND** memory $0010 is $42
- **WHEN** the processor executes `$C5 $10`
- **THEN** the accumulator is $42
- **AND** memory $0010 is $42
- **AND** the zero flag is set
- **AND** carry is set
- **AND** the program counter is $0002

### Requirement: A missing CMP operand leaves state unchanged
When `$C9` or `$C5` is given without an operand byte, the processor MUST throw and MUST leave registers, flags, memory, and the program counter unchanged.

#### Scenario: Immediate CMP without operand
- **GIVEN** the accumulator is $11
- **WHEN** the processor is given only the byte `$C9`
- **THEN** execution fails
- **AND** the accumulator is $11
- **AND** the program counter is $0000
