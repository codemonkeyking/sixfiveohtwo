# increment-decrement Specification

## Purpose

Lets programs increment and decrement a memory byte or the X and Y registers, updating N and Z without changing carry.

## Requirements

### Requirement: INC and DEC rewrite a memory byte
`INC` zp (`$E6`), zp,X (`$F6`), abs (`$EE`), and abs,X (`$FE`) MUST add 1 to the byte at the effective address. `DEC` zp (`$C6`), zp,X (`$D6`), abs (`$CE`), and abs,X (`$DE`) MUST subtract 1. Each MUST wrap in 8 bits, set N and Z from the stored result, MUST NOT change A, X, Y, or C, and MUST NOT add a page-cross cycle on abs,X.

#### Scenario: INC zero page
- **GIVEN** memory $10 is $7F
- **WHEN** the processor executes `$E6 $10`
- **THEN** memory $10 is $80
- **AND** the negative flag is set
- **AND** carry is clear

#### Scenario: DEC abs,X wraps
- **GIVEN** X is $01
- **AND** memory $2100 is $00
- **WHEN** the processor executes `$DE $FF $20`
- **THEN** memory $2100 is $FF
- **AND** the negative flag is set
- **AND** the program counter is $0003

### Requirement: INX INY DEX and DEY are implied
`INX` `$E8` and `INY` `$C8` MUST add 1 to X or Y. `DEX` `$CA` and `DEY` `$88` MUST subtract 1. Each MUST be one byte, wrap in 8 bits, set N and Z from that register, and MUST NOT change A or C.

#### Scenario: INX wraps
- **GIVEN** X is $FF
- **WHEN** the processor executes `$E8`
- **THEN** X is $00
- **AND** the zero flag is set
- **AND** the program counter is $0001

#### Scenario: DEY
- **GIVEN** Y is $01
- **WHEN** the processor executes `$88`
- **THEN** Y is $00
- **AND** the zero flag is set

### Requirement: A missing INC or DEC operand leaves state unchanged
When `$E6`, `$F6`, `$EE`, `$FE`, `$C6`, `$D6`, `$CE`, or `$DE` is given with too few operand bytes, the processor MUST throw and MUST leave registers, flags, memory, and the program counter unchanged.

#### Scenario: INC zp without operand
- **GIVEN** memory $0010 is $01
- **WHEN** the processor is given only the byte `$E6`
- **THEN** execution fails
- **AND** memory $0010 is $01
- **AND** the program counter is $0000
