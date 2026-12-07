# rts Specification

## Purpose

Gives the processor a hardware stack and RTS (`$60`) so a subroutine can return to its caller, including a monitor GO.

## Requirements

### Requirement: A reset processor has a full stack pointer
A newly created processor MUST report stack pointer `$FF`. Stack bytes MUST live at `$0100` plus the stack pointer. The stack pointer MUST wrap as an 8-bit value.

#### Scenario: Reset stack pointer
- **WHEN** a processor is created
- **THEN** its stack pointer is `$FF`

### Requirement: RTS pulls the return address
RTS (`$60`) MUST pull a 16-bit address from the stack (low byte first), set the program counter to that address plus one, and wrap the stack pointer on page `$01`. RTS MUST NOT change the accumulator, negative flag, or zero flag.

#### Scenario: Return to a pushed address
- **GIVEN** a reset processor
- **AND** the stack holds the address `$07FF` (low byte `$FF` at `$01FE`, high byte `$07` at `$01FF`)
- **AND** the stack pointer is `$FD`
- **WHEN** the processor executes `$60`
- **THEN** the program counter is `$0800`
- **AND** the stack pointer is `$FF`

#### Scenario: RTS leaves the accumulator and flags unchanged
- **GIVEN** the accumulator is `$42`
- **AND** the negative flag is clear
- **AND** the zero flag is clear
- **AND** the stack holds a return address
- **WHEN** the processor executes `$60`
- **THEN** the accumulator is `$42`
- **AND** the negative flag is clear
- **AND** the zero flag is clear
