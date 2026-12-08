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

### Requirement: CMP remaining modes compare A to memory
`CMP` abs (`$CD`), zp,X (`$D5`), abs,X (`$DD`), abs,Y (`$D9`), `(ind,X)` (`$C1`), and `(ind),Y` (`$D1`) MUST use the same effective-address rules as the matching LDA mode, including a page-cross extra cycle on abs,X/Y and `(ind),Y`. Each MUST compare A to that byte with the same N, Z, and C rules as immediate CMP, and MUST NOT change A or the source byte.

#### Scenario: CMP absolute equal
- **GIVEN** the accumulator is $42
- **AND** memory $2000 is $42
- **WHEN** the processor executes `$CD $00 $20`
- **THEN** the accumulator is $42
- **AND** the zero flag is set
- **AND** carry is set
- **AND** the program counter is $0003

#### Scenario: CMP zp,X less than
- **GIVEN** the accumulator is $01
- **AND** X is $01
- **AND** memory $11 is $02
- **WHEN** the processor executes `$D5 $10`
- **THEN** carry is clear
- **AND** the accumulator is $01

### Requirement: CPX and CPY compare the index register
`CPX` `#` (`$E0`), zp (`$E4`), and abs (`$EC`) MUST compare X. `CPY` `#` (`$C0`), zp (`$C4`), and abs (`$CC`) MUST compare Y. Immediate MUST be two bytes; zp two; abs three. Each MUST set Z when the register equals the value, C when the register is greater than or equal as unsigned 8-bit, and N from bit 7 of the 8-bit difference. Each MUST NOT change A, X, or Y.

#### Scenario: CPX immediate equal
- **GIVEN** X is $42
- **WHEN** the processor executes `$E0 $42`
- **THEN** X is $42
- **AND** the zero flag is set
- **AND** carry is set

#### Scenario: CPY zero page less than
- **GIVEN** Y is $01
- **AND** memory $10 is $02
- **WHEN** the processor executes `$C4 $10`
- **THEN** Y is $01
- **AND** carry is clear
- **AND** the negative flag is set

### Requirement: A missing compare operand leaves state unchanged
When `$CD`, `$D5`, `$DD`, `$D9`, `$C1`, `$D1`, `$E0`, `$E4`, `$EC`, `$C0`, `$C4`, or `$CC` is given with too few operand bytes, the processor MUST throw and MUST leave registers, flags, memory, and the program counter unchanged.

#### Scenario: CPX immediate without operand
- **GIVEN** X is $11
- **WHEN** the processor is given only the byte `$E0`
- **THEN** execution fails
- **AND** X is $11
- **AND** the program counter is $0000
