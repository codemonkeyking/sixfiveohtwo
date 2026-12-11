# Spec Delta

## ADDED Requirements

### Requirement: Legal opcodes use NMOS masswerk cycle costs
Every legal documented NMOS opcode MUST add the base cycle count from the MOS 6502 tables published at https://www.masswerk.at/6502/6502_instruction_set.html. Indexed reads marked `*` MUST add 1 when the effective address crosses a page. Relative branches marked `**` MUST add 1 when taken in the same page and 2 when taken across a page. Stores and RMW abs,X MUST NOT add a page-cross extra. 65C02 extra cycles MUST NOT be added.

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

### Requirement: Cycle total is instruction costs not a bus trace
The cycle total MUST be the sum of completed instruction costs from those tables. It MUST NOT model per-cycle bus activity. `BRK` MUST add 7 even when it does not push an interrupt frame. `JMP` indirect MUST add 5 with the NMOS same-page vector wrap, not a 65C02 extra cycle.

#### Scenario: BRK bills seven without a vector fetch
- **GIVEN** a reset processor
- **WHEN** the processor executes `$00`
- **THEN** the cycle total is 7
