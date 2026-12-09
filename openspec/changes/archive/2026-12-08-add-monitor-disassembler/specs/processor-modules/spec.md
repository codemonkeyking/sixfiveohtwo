# Spec Delta

## MODIFIED Requirements

### Requirement: Callers import the processor from cpu.js
`createCpu`, `executeBytes`, `callFromMemory`, `runFromMemory`, `parseHexBytes`, `formatState`, and `disassemble` MUST remain the public processor operations and MUST be imported from `cpu.js`. Instruction category modules MUST NOT become the session or test entry point.

#### Scenario: Existing imports
- **WHEN** the session, monitor, unit tests, or step definitions create a processor or execute bytes
- **THEN** they import those operations from `cpu.js`

#### Scenario: Listing does not execute
- **GIVEN** a reset processor
- **AND** memory $0800 is $A9
- **AND** memory $0801 is $42
- **WHEN** `disassemble` lists from $0800 through $0801
- **THEN** the listing names `LDA #$42`
- **AND** the accumulator remains $00
- **AND** the program counter remains $0000
- **AND** the cycle total remains 0
