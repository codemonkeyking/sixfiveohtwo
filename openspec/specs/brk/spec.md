# brk Specification

## Purpose

Defines BRK (`$00`) as a 1-byte stop so GO can return to the monitor without taking the IRQ/BRK vector, and an opt-in hardware BRK for programs that install a handler.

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

### Requirement: Hardware BRK is opt-in
With `HardwareBRK` set on the processor, BRK MUST push PC+2 (high byte, then low) and the status with B and bit 5 set, set the interrupt-disable flag, and load PC from `$FFFE`/`$FFFF`, and `RunFromMemory` MUST NOT report a `brk` stop for it. With it clear, BRK MUST behave as the one-byte stop above.

#### Scenario: BRK takes the vector
- **GIVEN** `HardwareBRK` is set and `$FFFE`/`$FFFF` hold `$9000`
- **WHEN** the processor executes `$00` at `$0800`
- **THEN** the program counter is `$9000`, the interrupt-disable flag is set, and the stack holds `$08 $02` and the status

#### Scenario: RTI returns past the padding byte
- **GIVEN** `HardwareBRK` is set and the handler is `RTI`
- **WHEN** the program runs `BRK` at `$0800`
- **THEN** execution resumes at `$0802`
