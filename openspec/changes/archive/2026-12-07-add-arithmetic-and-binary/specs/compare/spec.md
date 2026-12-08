# Spec Delta

## ADDED Requirements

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
