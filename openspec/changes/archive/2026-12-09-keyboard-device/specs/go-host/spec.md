# Spec Delta

## MODIFIED Requirements

### Requirement: go65 executes loaded files then exits
After successful loads, `go65` MUST execute from the first file origin, or from `$0C00` when no origin was set. When that run stops with RTS or an unknown opcode, it MUST exit without starting the resident monitor. A pause at RDKEY MUST NOT count as completion.

#### Scenario: hello.asm then exit
- **WHEN** `go65` is given `examples/hello.asm`
- **THEN** it executes the loaded program
- **AND** when that run completes it does not start the resident monitor

#### Scenario: RDKEY is not complete
- **WHEN** `go65` runs a loaded program that pauses at RDKEY
- **THEN** it does not exit solely because of that pause

## ADDED Requirements

### Requirement: go65 resumes RDKEY from the keyboard device
When a loaded `.asm` run pauses at RDKEY, `go65` MUST fill `$27` from the keyboard device and resume. Exhausted input or Ctrl+C MUST end the process without starting the monitor.

#### Scenario: One key then resume
- **GIVEN** a file run paused at `$FD0C` with `$27` empty
- **WHEN** the keyboard device supplies `$31`
- **THEN** `$27` is `$B1`
- **AND** execution continues
