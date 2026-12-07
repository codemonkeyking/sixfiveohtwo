# hex-monitor Specification

## Purpose

Gives an operator an Apple IIe– and C64-inspired hex monitor: inspect memory, deposit bytes at an address, and read processor state without treating typed hex as instructions to run.

## Requirements

### Requirement: The session is a hex monitor
The program MUST present a hex monitor prompt. Typed lines MUST be monitor commands. The monitor MUST NOT execute a line as a 6502 instruction stream.

#### Scenario: Prompt is shown
- **WHEN** the program starts on a terminal
- **THEN** it prints a monitor prompt

#### Scenario: A bare instruction stream is not executed
- **GIVEN** a reset processor
- **WHEN** the operator enters `A9 42`
- **THEN** the monitor reports that the line is not a valid command
- **AND** the accumulator remains $00
- **AND** the program counter remains $0000
- **AND** the cycle total remains 0

### Requirement: An address dumps one byte
A line that is a 16-bit hex address MUST print that address and the single byte stored there. Addresses MUST wrap at 16 bits. An optional `$` prefix MUST be accepted.

#### Scenario: Examine a zero-page location
- **GIVEN** memory $0010 holds $42
- **WHEN** the operator enters `10`
- **THEN** the monitor prints address $0010 and the byte $42

#### Scenario: Examine with a dollar prefix
- **GIVEN** memory $C000 holds $EA
- **WHEN** the operator enters `$C000`
- **THEN** the monitor prints address $C000 and the byte $EA

### Requirement: A range dumps consecutive bytes
A line of the form `start.end` MUST print every byte from `start` through `end` inclusive, wrapping at 16 bits. Each printed row MUST begin with the address of its first byte.

#### Scenario: Dump eight bytes
- **GIVEN** memory $0800 through $0807 holds $A9 $42 $85 $10 $A9 $00 $A5 $10
- **WHEN** the operator enters `800.807`
- **THEN** the monitor prints those eight bytes starting at address $0800

#### Scenario: A dump wraps the address space
- **GIVEN** memory $FFFF holds $AA and memory $0000 holds $BB
- **WHEN** the operator enters `FFFF.0000`
- **THEN** the monitor prints $AA at $FFFF and $BB at $0000

### Requirement: A colon deposits hex bytes
A line of the form `address: bytes` MUST write each parsed byte into memory in order, starting at `address`, wrapping at 16 bits. The deposit MUST NOT change the accumulator, flags, program counter, or cycle total.

#### Scenario: Poke a short program
- **GIVEN** a reset processor
- **WHEN** the operator enters `800: A9 42`
- **THEN** memory $0800 is $A9
- **AND** memory $0801 is $42
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

#### Scenario: Deposit wraps the address space
- **GIVEN** a reset processor
- **WHEN** the operator enters `FFFF: AA BB`
- **THEN** memory $FFFF is $AA
- **AND** memory $0000 is $BB

### Requirement: R prints processor state
The command `R` MUST print the current accumulator, negative flag, zero flag, program counter, and cycle total in the same form as the processor state line.

#### Scenario: Registers after reset
- **GIVEN** a reset processor
- **WHEN** the operator enters `R`
- **THEN** the monitor prints `A=$00 N=0 Z=0 PC=$0000 CYC=0`

### Requirement: A bad command leaves state unchanged
A line that is not a valid examine, range dump, deposit, register, or quit command MUST be rejected. The processor and memory MUST be unchanged. The error MUST be reported without printing a dump or a register line as if the command succeeded.

#### Scenario: Unknown command
- **GIVEN** memory $0010 holds $00
- **WHEN** the operator enters `M 10`
- **THEN** the monitor reports an error
- **AND** memory $0010 remains $00

#### Scenario: Incomplete deposit
- **GIVEN** a reset processor
- **WHEN** the operator enters `800:`
- **THEN** the monitor reports an error
- **AND** memory $0800 remains $00

### Requirement: The operator can leave the monitor
The commands `X`, `q`, `quit`, and `exit` MUST end the session.

#### Scenario: C64-style exit
- **WHEN** the operator enters `X`
- **THEN** the monitor session ends

#### Scenario: Quit word
- **WHEN** the operator enters `quit`
- **THEN** the monitor session ends
