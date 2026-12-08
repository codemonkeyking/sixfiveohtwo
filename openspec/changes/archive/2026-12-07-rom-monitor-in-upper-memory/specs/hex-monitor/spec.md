# Spec Delta

## ADDED Requirements

### Requirement: The computer loads the monitor at $F000
Creating a computer MUST place the monitor routine in `$F000`–`$F7FF`. That image MUST NOT occupy `$F800` or above.

#### Scenario: Monitor bytes sit below the kernal
- **WHEN** a computer is created
- **THEN** memory `$F000` is not `$00`
- **AND** memory `$F800` is kernal text

### Requirement: A command line comes from RDKEY
The resident routine MUST read the operator line by calling `$FD0C` until carriage return. It MUST store the line bytes, without the carriage return, at `$0200`.

#### Scenario: Examine leaves the line in the buffer
- **GIVEN** a reset processor
- **AND** memory `$0010` holds `$42`
- **WHEN** the operator enters `10`
- **THEN** memory `$0200` is `$31`
- **AND** memory `$0201` is `$30`

### Requirement: Monitor text is written through COUT
Dump lines, the register line, and command errors MUST be written by calling `$FDED`.

#### Scenario: A one-byte dump is on the text page
- **GIVEN** a reset processor
- **AND** memory `$0010` holds `$42`
- **WHEN** the operator enters `10`
- **THEN** the glyph plane contains the text `$0010: 42`

### Requirement: The monitor routine is not charged to the operator
A command other than GO MUST leave the operator cycle total unchanged. GO MUST add only the cycles of the user program.

#### Scenario: Deposit does not keep the monitor's cycles
- **GIVEN** a reset processor
- **WHEN** the operator enters `800: A9 42`
- **THEN** the cycle total remains 0

## MODIFIED Requirements

### Requirement: The session is a hex monitor
The program MUST present a hex monitor prompt. Typed lines MUST be monitor commands performed by the resident routine at `$F000`, which reads each character with `RDKEY`. The monitor MUST NOT execute a line as a 6502 instruction stream.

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
