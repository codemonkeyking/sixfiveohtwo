# processor-modules Specification

## Purpose

The processor stays a stable import surface while opcode families live in separate modules so each family can grow without enlarging the decode/execute runtime.

## Requirements

### Requirement: Callers import the processor from internal/cpu
`New`, `ExecuteBytes`, `CallFromMemory`, `RunFromMemory`, `ParseHexBytes`, `FormatState`, and `Disassemble` MUST remain the public processor operations and MUST be imported from `internal/cpu`. Instruction category packages MUST NOT become the session or test entry point.

#### Scenario: Existing imports
- **WHEN** the session, monitor, or unit tests create a processor or execute bytes
- **THEN** they import those operations from `internal/cpu`

#### Scenario: Listing does not execute
- **GIVEN** a reset processor
- **AND** memory $0800 is $A9
- **AND** memory $0801 is $42
- **WHEN** `Disassemble` lists from $0800 through $0801
- **THEN** the listing names `LDA #$42`
- **AND** the accumulator remains $00
- **AND** the program counter remains $0000
- **AND** the cycle total remains 0

### Requirement: Opcode handlers are registered by category
Official opcode handlers MUST be defined in category packages for registers (load/store and TAX, TAY, TXA, TYA, TSX, TXS), flags (set/clear including CLD, SED, CLI, SEI), branches, math (ADC, SBC, CMP, CPX, CPY, AND, ORA, EOR, BIT, ASL, LSR, ROL, ROR, INC, DEC, INX, INY, DEX, DEY), and control (BRK, RTS, NOP, JMP, JSR, PHA, PHP, PLA, PLP, RTI). `internal/cpu` MUST assemble those handlers into one decode table. Executing a previously implemented opcode MUST keep the same register, flag, memory, program-counter, and cycle behavior.

#### Scenario: Immediate load after the split
- **WHEN** a reset processor executes the hex bytes `A9 42`
- **THEN** the accumulator is $42 and the program counter is $0002

#### Scenario: Unknown opcode after the split
- **WHEN** `ExecuteBytes` is given an unimplemented opcode
- **THEN** it reports an error and leaves the processor unchanged
