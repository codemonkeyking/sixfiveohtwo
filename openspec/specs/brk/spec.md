# brk Specification

## Purpose

Defines BRK (`$00`) as a 1-byte stop so GO can return to the monitor without taking the IRQ/BRK vector.

## Requirements

### Requirement: BRK is a one-byte stop
BRK (`$00`) MUST advance the program counter by 1 and MUST NOT change the accumulator, negative flag, zero flag, or stack pointer. BRK MUST NOT read `$FFFE` or `$FFFF`.

#### Scenario: BRK steps past itself
- **GIVEN** a reset processor with program counter $0800
- **WHEN** the processor executes `$00`
- **THEN** the program counter is $0801
- **AND** the stack pointer is $FF
- **AND** the accumulator is $00

#### Scenario: BRK leaves flags unchanged
- **GIVEN** the accumulator is $80
- **AND** the negative flag is set
- **AND** the zero flag is clear
- **WHEN** the processor executes `$00`
- **THEN** the accumulator is $80
- **AND** the negative flag is set
- **AND** the zero flag is clear
