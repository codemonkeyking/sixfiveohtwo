# Spec Delta

## MODIFIED Requirements

### Requirement: Legal opcodes use NMOS masswerk cycle costs
Every legal documented NMOS opcode MUST add the base cycle count from the MOS 6502 tables published at https://www.masswerk.at/6502/6502_instruction_set.html. Indexed reads marked `*` MUST add 1 when the effective address crosses a page. Relative branches marked `**` MUST add 1 when taken in the same page and 2 when taken across a page. Stores and RMW abs,X MUST NOT add a page-cross extra. On the NMOS processor, 65C02 extra cycles MUST NOT be added.

#### Scenario: Base table matches masswerk
- **WHEN** every legal NMOS opcode is registered
- **THEN** its base cycle cost equals the masswerk NMOS column for that opcode

#### Scenario: Indexed read page cross adds one
- **GIVEN** X is $01
- **WHEN** the processor executes LDA abs,X `$BD $FF $20`
- **THEN** the cycle total is 5

#### Scenario: Taken branch to another page adds two
- **GIVEN** the zero flag is set
- **AND** the program counter is $00FD
- **WHEN** the processor executes `$F0 $01`
- **THEN** the cycle total is 4

#### Scenario: STA abs,X stays five with a page cross
- **GIVEN** X is $01
- **WHEN** the processor executes `$9D $FF $20`
- **THEN** the cycle total is 5

#### Scenario: ASL abs,X stays seven with a page cross
- **GIVEN** X is $01
- **WHEN** the processor executes `$1E $FF $20`
- **THEN** the cycle total is 7
