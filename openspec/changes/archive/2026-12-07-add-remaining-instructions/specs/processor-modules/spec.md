# Spec Delta

## MODIFIED Requirements

### Requirement: Opcode handlers are registered by category
Official opcode handlers MUST be defined in category modules for registers (load/store and TAX, TAY, TXA, TYA, TSX, TXS), flags (set/clear including CLD, SED, CLI, SEI), branches, math (ADC, SBC, CMP, CPX, CPY, AND, ORA, EOR, BIT, ASL, LSR, ROL, ROR, INC, DEC, INX, INY, DEX, DEY), and control (BRK, RTS, NOP, JMP, JSR, PHA, PHP, PLA, PLP, RTI). `cpu.js` MUST assemble those handlers into one decode table. Executing a previously implemented opcode MUST keep the same register, flag, memory, program-counter, and cycle behavior.

#### Scenario: Immediate load after the split
- **WHEN** a reset processor executes the hex bytes `A9 42`
- **THEN** the accumulator is $42 and the program counter is $0002

#### Scenario: Unknown opcode after the split
- **WHEN** `executeBytes` is given an unimplemented opcode
- **THEN** it throws and leaves the processor unchanged
