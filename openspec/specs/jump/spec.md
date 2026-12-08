# jump Specification

## Purpose

Lets a program set the program counter from an absolute address or from a pointer in memory, including the NMOS wrap when that pointer sits on a page boundary.

## Requirements

### Requirement: JMP absolute sets the program counter
`JMP` abs (`$4C`) MUST be three bytes. It MUST set the program counter to the 16-bit operand (low byte first) and MUST NOT change the accumulator, flags, or stack pointer.

#### Scenario: Jump to $2000
- **GIVEN** a reset processor
- **WHEN** the processor executes `$4C $00 $20`
- **THEN** the program counter is `$2000`
- **AND** the stack pointer is `$FF`

#### Scenario: Incomplete JMP absolute leaves the processor unchanged
- **GIVEN** a reset processor
- **WHEN** the processor is given `$4C $00`
- **THEN** execution fails
- **AND** the program counter is `$0000`

### Requirement: JMP indirect follows a pointer with page wrap
`JMP` ind (`$6C`) MUST be three bytes. It MUST set the program counter from the 16-bit pointer at the operand address. When the pointer low byte is `$FF`, the high byte MUST be read from the same page at offset `$00`.

#### Scenario: Jump through a pointer
- **GIVEN** memory `$3000` is `$00`
- **AND** memory `$3001` is `$40`
- **WHEN** the processor executes `$6C $00 $30`
- **THEN** the program counter is `$4000`

#### Scenario: Indirect pointer wraps inside the page
- **GIVEN** memory `$30FF` is `$00`
- **AND** memory `$3000` is `$40`
- **AND** memory `$3100` is `$99`
- **WHEN** the processor executes `$6C $FF $30`
- **THEN** the program counter is `$4000`
