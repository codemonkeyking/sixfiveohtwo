# bitwise-logic Specification

## Purpose

Lets programs AND, OR, and exclusive-OR a memory or immediate byte into A, and test bits with BIT.

## Requirements

### Requirement: AND ORA and EOR update A N and Z
`AND` `$29`, `ORA` `$09`, and `EOR` `$49` MUST be two bytes. Each MUST set A to the bitwise AND, OR, or XOR of A and the operand, set N from bit 7 of A, set Z when A is zero, and MUST NOT change C or V.

#### Scenario: AND immediate
- **GIVEN** the accumulator is $F0
- **WHEN** the processor executes `$29 $0F`
- **THEN** the accumulator is $00
- **AND** the zero flag is set
- **AND** carry is clear

#### Scenario: ORA immediate
- **GIVEN** the accumulator is $0F
- **WHEN** the processor executes `$09 $F0`
- **THEN** the accumulator is $FF
- **AND** the negative flag is set

#### Scenario: EOR immediate
- **GIVEN** the accumulator is $FF
- **WHEN** the processor executes `$49 $0F`
- **THEN** the accumulator is $F0
- **AND** the negative flag is set

### Requirement: Logic reads use the same addresses as LDA
Zero page (`$25` `$05` `$45`), zp,X (`$35` `$15` `$55`), abs (`$2D` `$0D` `$4D`), abs,X (`$3D` `$1D` `$5D`), abs,Y (`$39` `$19` `$59`), `(ind,X)` (`$21` `$01` `$41`), and `(ind),Y` (`$31` `$11` `$51`) MUST read the same effective address as the matching LDA mode, including NMOS zero-page wrap and a page-cross extra cycle on abs,X/Y and `(ind),Y`. They MUST NOT write the source byte.

#### Scenario: AND zero page
- **GIVEN** the accumulator is $FF
- **AND** memory $10 is $0F
- **WHEN** the processor executes `$25 $10`
- **THEN** the accumulator is $0F
- **AND** memory $10 is $0F

#### Scenario: ORA (ind),Y
- **GIVEN** the accumulator is $00
- **AND** Y is $01
- **AND** memory $10 is $00
- **AND** memory $11 is $20
- **AND** memory $2001 is $80
- **WHEN** the processor executes `$11 $10`
- **THEN** the accumulator is $80
- **AND** the negative flag is set

### Requirement: BIT copies memory bits into N and V
`BIT` zp (`$24`) MUST be two bytes. `BIT` abs (`$2C`) MUST be three bytes. Each MUST set N from bit 7 of the memory byte, V from bit 6, and Z when A AND that byte is zero. Each MUST NOT change A or C.

#### Scenario: BIT zero page
- **GIVEN** the accumulator is $00
- **AND** memory $10 is $C0
- **WHEN** the processor executes `$24 $10`
- **THEN** the accumulator is $00
- **AND** the negative flag is set
- **AND** overflow is set
- **AND** the zero flag is set

#### Scenario: BIT absolute
- **GIVEN** the accumulator is $01
- **AND** memory $2000 is $01
- **WHEN** the processor executes `$2C $00 $20`
- **THEN** the zero flag is clear
- **AND** the negative flag is clear
- **AND** overflow is clear

### Requirement: A missing logic operand leaves state unchanged
When any AND, ORA, EOR, or BIT encoding is given with too few operand bytes, the processor MUST throw and MUST leave registers, flags, memory, and the program counter unchanged.

#### Scenario: AND immediate without operand
- **GIVEN** the accumulator is $11
- **WHEN** the processor is given only the byte `$29`
- **THEN** execution fails
- **AND** the accumulator is $11
- **AND** the program counter is $0000
