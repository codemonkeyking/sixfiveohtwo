# absolute-load-store Specification

## Purpose

Loads and stores the accumulator at a 16-bit little-endian address so a program can use memory outside the zero page.

## Requirements

### Requirement: STA absolute writes the accumulator
`STA` absolute (`$8D`) MUST be three bytes: opcode, address low, address high. It MUST write the accumulator to that address, MUST NOT change A, N, or Z, and MUST advance the program counter by 3.

#### Scenario: Store to $2000
- **GIVEN** the accumulator is $42
- **AND** N is clear
- **AND** Z is clear
- **WHEN** the processor executes `$8D $00 $20`
- **THEN** memory $2000 is $42
- **AND** the accumulator is $42
- **AND** the program counter is $0003

#### Scenario: Store wraps instruction bytes at the end of memory
- **GIVEN** the program counter is $FFFF
- **AND** the accumulator is $99
- **WHEN** the processor executes `$8D $00 $20`
- **THEN** memory $FFFF is $8D
- **AND** memory $0000 is $00
- **AND** memory $0001 is $20
- **AND** memory $2000 is $99
- **AND** the program counter is $0002

### Requirement: LDA absolute loads the accumulator
`LDA` absolute (`$AD`) MUST be three bytes: opcode, address low, address high. It MUST load that memory byte into A, set N from bit 7, set Z when the value is zero, leave that memory byte unchanged, and advance the program counter by 3.

#### Scenario: Load $80 from $2000
- **GIVEN** memory $2000 is $80
- **WHEN** the processor executes `$AD $00 $20`
- **THEN** the accumulator is $80
- **AND** the negative flag is set
- **AND** the zero flag is clear
- **AND** memory $2000 is $80
- **AND** the program counter is $0003

#### Scenario: Load zero from $2000
- **GIVEN** memory $2000 is $00
- **WHEN** the processor executes `$AD $00 $20`
- **THEN** the accumulator is $00
- **AND** the zero flag is set
- **AND** the negative flag is clear

### Requirement: A missing absolute operand leaves state unchanged
When `$AD` or `$8D` is given with fewer than two operand bytes, the processor MUST throw and MUST leave registers, flags, memory, and the program counter unchanged.

#### Scenario: LDA absolute with no operand
- **GIVEN** the program counter is $0800
- **WHEN** the processor is given only the byte `$AD`
- **THEN** execution fails
- **AND** the program counter is $0800

#### Scenario: STA absolute with one operand byte
- **GIVEN** the accumulator is $11
- **AND** the program counter is $0800
- **WHEN** the processor is given `$8D $00`
- **THEN** execution fails
- **AND** the accumulator is $11
- **AND** the program counter is $0800
- **AND** memory $0800 is $00
