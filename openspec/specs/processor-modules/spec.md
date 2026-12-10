# processor-modules Specification

## Purpose

The processor stays a stable import surface while opcode families live in separate modules so each family can grow without enlarging the decode/execute runtime.

## Requirements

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

### Requirement: Opcode handlers are registered by category
Official opcode handlers MUST be defined in category modules for registers (load/store and TAX, TAY, TXA, TYA, TSX, TXS), flags (set/clear including CLD, SED, CLI, SEI), branches, math (ADC, SBC, CMP, CPX, CPY, AND, ORA, EOR, BIT, ASL, LSR, ROL, ROR, INC, DEC, INX, INY, DEX, DEY), and control (BRK, RTS, NOP, JMP, JSR, PHA, PHP, PLA, PLP, RTI). `cpu.js` MUST assemble those handlers into one decode table. Executing a previously implemented opcode MUST keep the same register, flag, memory, program-counter, and cycle behavior.

#### Scenario: Immediate load after the split
- **WHEN** a reset processor executes the hex bytes `A9 42`
- **THEN** the accumulator is $42 and the program counter is $0002

#### Scenario: Unknown opcode after the split
- **WHEN** `executeBytes` is given an unimplemented opcode
- **THEN** it throws and leaves the processor unchanged

### Requirement: Go callers import the processor package
Go session, monitor, and tests MUST create a processor and execute bytes through the public Go processor package. Instruction-family packages MUST NOT become that entry point. Node callers MUST still import `cpu.js`.

#### Scenario: Go imports
- **WHEN** a Go test or the Go monitor creates a processor or executes bytes
- **THEN** it imports those operations from the public processor package

#### Scenario: Node imports remain
- **WHEN** the Node session, monitor, unit tests, or step definitions create a processor
- **THEN** they import those operations from `cpu.js`
