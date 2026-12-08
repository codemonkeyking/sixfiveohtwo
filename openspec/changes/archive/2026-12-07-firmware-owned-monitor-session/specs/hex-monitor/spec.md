# Spec Delta

## ADDED Requirements

### Requirement: The process launches the resident monitor
Starting the program MUST create the computer, set the program counter to `$F000`, and run the resident routine until quit. It MUST NOT parse typed lines as monitor commands in the host.

#### Scenario: Launch leaves the CPU in the monitor
- **WHEN** the program starts
- **THEN** the processor is running from `$F000`
- **AND** the host is not reading commands with a line parser

### Requirement: Keyboard bytes fill RDKEY
While the monitor waits at `$FD0C` with `$27` empty, each host input byte MUST be stored at `$27` with bit 7 set. The host MUST resume without resetting the program counter.

#### Scenario: A typed line reaches the ROM buffer
- **GIVEN** the program is waiting in the monitor
- **WHEN** the operator types `10` and return
- **THEN** memory `$0200` is `$31`
- **AND** memory `$0201` is `$30`

## MODIFIED Requirements

### Requirement: The session is a hex monitor
The program MUST present a hex monitor prompt written by the resident routine at `$F000` through `$FDED`. Typed characters MUST be monitor commands performed by that routine, which reads each character with `RDKEY`. The monitor MUST NOT execute a line as a 6502 instruction stream. The host MUST NOT print the prompt or dispatch commands from a line event.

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
