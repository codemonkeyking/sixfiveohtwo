# Spec Delta

## MODIFIED Requirements

### Requirement: Opcode handlers are registered by category
Official opcode handlers MUST be defined in category modules for registers (load/store and TAX, TAY, TXA, TYA, TSX, TXS), flags (set/clear including CLD, SED, CLI, SEI), branches, math (ADC, SBC, CMP, CPX, CPY, AND, ORA, EOR, BIT, ASL, LSR, ROL, ROR, INC, DEC, INX, INY, DEX, DEY), and control (BRK, RTS, NOP, JMP, JSR, PHA, PHP, PLA, PLP, RTI). The crate `cpu` MUST assemble those handlers into one decode table.

#### Scenario: Immediate load after the split
- **WHEN** a reset processor executes the hex bytes `A9 42`
- **THEN** the accumulator is $42 and the program counter is $0002

#### Scenario: Unknown opcode after the split
- **WHEN** `ExecuteBytes` is given an unimplemented opcode
- **THEN** it reports an error and leaves the processor unchanged

## ADDED Requirements

### Requirement: The categories change no behavior
Executing an opcode that was implemented before the split into categories MUST keep the same register, flag, memory, program-counter, and cycle behavior.

#### Scenario: Load X after the split
- **WHEN** a reset processor executes the hex bytes `A2 05`
- **THEN** X is $05, the program counter is $0002 and 2 cycles have passed
