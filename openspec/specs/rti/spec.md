# rti Specification

## Purpose

Lets a program leave an interrupt-style stack frame by restoring packed status and the stacked program counter without adding one, unlike RTS.

## Requirements

### Requirement: RTI pulls status then the program counter
`RTI` (`$40`) MUST be one byte. It MUST pull P with the same flag rules as PLP, then pull PC low then high, and set the program counter to that address with no extra increment.

#### Scenario: Return to a stacked address
- **GIVEN** a reset processor
- **AND** the stack holds status `$01` at `$01FD`, low `$00` at `$01FE`, high `$20` at `$01FF`
- **AND** the stack pointer is `$FC`
- **WHEN** the processor executes `$40`
- **THEN** the program counter is `$2000`
- **AND** carry is set
- **AND** the stack pointer is `$FF`

#### Scenario: RTI does not add one like RTS
- **GIVEN** a reset processor
- **AND** the stack holds status `$00` at `$01FD`, low `$FF` at `$01FE`, high `$07` at `$01FF`
- **AND** the stack pointer is `$FC`
- **WHEN** the processor executes `$40`
- **THEN** the program counter is `$07FF`
