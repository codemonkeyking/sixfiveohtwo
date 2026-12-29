# processor-modules Specification

## Purpose

The processor stays a stable import surface while opcode families live in separate modules so each family can grow without enlarging the decode/execute runtime.

## Requirements

### Requirement: Opcode handlers are registered by category
Official opcode handlers MUST be defined in category modules for registers (load/store and TAX, TAY, TXA, TYA, TSX, TXS), flags (set/clear including CLD, SED, CLI, SEI), branches, math (ADC, SBC, CMP, CPX, CPY, AND, ORA, EOR, BIT, ASL, LSR, ROL, ROR, INC, DEC, INX, INY, DEX, DEY), and control (BRK, RTS, NOP, JMP, JSR, PHA, PHP, PLA, PLP, RTI). The crate `cpu` MUST assemble those handlers into one decode table.

#### Scenario: Immediate load after the split
- **WHEN** a reset processor executes the hex bytes `A9 42`
- **THEN** the accumulator is $42 and the program counter is $0002

#### Scenario: Unknown opcode after the split
- **WHEN** `ExecuteBytes` is given an unimplemented opcode
- **THEN** it reports an error and leaves the processor unchanged

### Requirement: Callers use the processor from the crate cpu
The processor operations (create, execute bytes, call and run from memory, parse hex bytes, format the state, disassemble) MUST be public in the crate `cpu`. The modules of the instruction families MUST NOT be the entry point of a session or a test.

#### Scenario: Existing callers
- **WHEN** the session, monitor, or unit tests create a processor or execute bytes
- **THEN** they use those operations from the crate `cpu`

#### Scenario: Listing does not execute
- **GIVEN** a reset processor
- **AND** memory $0800 is $A9
- **AND** memory $0801 is $42
- **WHEN** `Disassemble` lists from $0800 through $0801
- **THEN** the listing names `LDA #$42`
- **AND** the accumulator remains $00
- **AND** the program counter remains $0000
- **AND** the cycle total remains 0

### Requirement: The categories change no behavior
Executing an opcode that was implemented before the split into categories MUST keep the same register, flag, memory, program-counter, and cycle behavior.

#### Scenario: Load X after the split
- **WHEN** a reset processor executes the hex bytes `A2 05`
- **THEN** X is $05, the program counter is $0002 and 2 cycles have passed
