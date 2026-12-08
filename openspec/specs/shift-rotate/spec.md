# shift-rotate Specification

## Purpose

Lets programs shift and rotate A or a memory byte through carry, updating N, Z, and C.

## Requirements

### Requirement: Accumulator shifts and rotates are one byte
`ASL` A (`$0A`) MUST shift A left, set C from the old bit 7, and fill bit 0 with 0. `LSR` A (`$4A`) MUST shift A right, set C from the old bit 0, and fill bit 7 with 0. `ROL` A (`$2A`) MUST rotate A left through C. `ROR` A (`$6A`) MUST rotate A right through C. Each MUST set N from bit 7 of the result and Z when the result is zero.

#### Scenario: ASL A
- **GIVEN** the accumulator is $80
- **WHEN** the processor executes `$0A`
- **THEN** the accumulator is $00
- **AND** carry is set
- **AND** the zero flag is set

#### Scenario: LSR A
- **GIVEN** the accumulator is $01
- **WHEN** the processor executes `$4A`
- **THEN** the accumulator is $00
- **AND** carry is set

#### Scenario: ROL A through carry
- **GIVEN** the accumulator is $80
- **AND** carry is set
- **WHEN** the processor executes `$2A`
- **THEN** the accumulator is $01
- **AND** carry is set

#### Scenario: ROR A through carry
- **GIVEN** the accumulator is $01
- **AND** carry is set
- **WHEN** the processor executes `$6A`
- **THEN** the accumulator is $80
- **AND** carry is set
- **AND** the negative flag is set

### Requirement: Memory RMW uses the same shift rules
`ASL` `$06` `$16` `$0E` `$1E`, `LSR` `$46` `$56` `$4E` `$5E`, `ROL` `$26` `$36` `$2E` `$3E`, and `ROR` `$66` `$76` `$6E` `$7E` MUST read the effective address (zp, zp,X wrap, abs, or abs,X), apply the matching accumulator operation to that byte, write it back, and MUST NOT change A. Absolute indexed RMW MUST NOT add a page-cross cycle.

#### Scenario: ASL zero page
- **GIVEN** memory $10 is $40
- **WHEN** the processor executes `$06 $10`
- **THEN** memory $10 is $80
- **AND** the negative flag is set
- **AND** carry is clear

#### Scenario: ROR abs,X writes across a page
- **GIVEN** X is $01
- **AND** carry is clear
- **AND** memory $2100 is $01
- **WHEN** the processor executes `$7E $FF $20`
- **THEN** memory $2100 is $00
- **AND** carry is set
- **AND** the program counter is $0003

### Requirement: A missing shift operand leaves state unchanged
When a memory ASL, LSR, ROL, or ROR encoding is given with too few operand bytes, the processor MUST throw and MUST leave registers, flags, memory, and the program counter unchanged.

#### Scenario: ASL zp without operand
- **GIVEN** memory $0010 is $01
- **WHEN** the processor is given only the byte `$06`
- **THEN** execution fails
- **AND** memory $0010 is $01
- **AND** the program counter is $0000
