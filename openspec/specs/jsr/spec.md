# jsr Specification

## Purpose

Lets a program call a subroutine by stacking a return address that RTS later pulls, matching the existing stack and RTS contract.

## Requirements

### Requirement: JSR pushes a return address and jumps
`JSR` abs (`$20`) MUST be three bytes. It MUST push the address of the last byte of the instruction (high byte first), wrap the stack pointer on page `$01`, and set the program counter to the 16-bit operand. It MUST NOT change the accumulator or flags.

#### Scenario: Call $2000 from $0800
- **GIVEN** a reset processor with program counter `$0800`
- **WHEN** the processor executes `$20 $00 $20`
- **THEN** the program counter is `$2000`
- **AND** the stack pointer is `$FD`
- **AND** memory `$01FF` is `$08`
- **AND** memory `$01FE` is `$02`

#### Scenario: RTS after JSR returns to the next instruction
- **GIVEN** a reset processor with program counter `$0800`
- **WHEN** the processor executes `$20 $00 $20` then executes `$60` at `$2000`
- **THEN** the program counter is `$0803`
- **AND** the stack pointer is `$FF`

#### Scenario: Incomplete JSR leaves the processor unchanged
- **GIVEN** a reset processor
- **WHEN** the processor is given `$20 $00`
- **THEN** execution fails
- **AND** the stack pointer is `$FF`
