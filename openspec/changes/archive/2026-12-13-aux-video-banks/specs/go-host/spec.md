## MODIFIED Requirements

### Requirement: go65 executes loaded files then exits
After successful loads, `go65` MUST execute from the first file origin, or from `$0800` when no origin was set. When that run stops with RTS or an unknown opcode, it MUST exit without starting the resident monitor. A pause at RDKEY MUST NOT count as completion.

#### Scenario: hello.asm then exit
- **WHEN** `go65` is given `examples/hello.asm`
- **THEN** it executes the loaded program
- **AND** when that run completes it does not start the resident monitor

#### Scenario: RDKEY is not complete
- **WHEN** `go65` runs a loaded program that pauses at RDKEY
- **THEN** it does not exit solely because of that pause

### Requirement: Go computer loads shared firmware
Creating a computer MUST assemble `rom/kernal.asm` and `rom/monitor.asm` into the 64KiB map and MUST load the default palette at text bank `$1300`.

#### Scenario: Monitor sits at $F000
- **WHEN** a Go computer is created
- **THEN** memory at `$F000` contains the assembled monitor
- **AND** the RGBA table at text bank `$1300` is initialized
