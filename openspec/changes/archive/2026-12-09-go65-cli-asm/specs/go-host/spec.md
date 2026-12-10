# Spec Delta

## MODIFIED Requirements

### Requirement: Go launch starts the resident monitor
When `go65` is invoked with no file operands, it MUST create the computer, set the program counter to `$F000`, and run until quit. It MUST NOT parse typed lines as monitor commands in the host.

#### Scenario: Process entry
- **WHEN** `go65` starts with a TTY and no file operands
- **THEN** the resident routine at `$F000` owns the `*` prompt
- **AND** the launch package does not dispatch examine, deposit, or GO from a typed line

## ADDED Requirements

### Requirement: go65 prints common help flags
`go65` MUST accept `-h` and `-help`. It MUST print usage on stdout and exit 0 without creating a session.

#### Scenario: Help
- **WHEN** `go65` is invoked with `-h` or `-help`
- **THEN** it prints usage that names assembly file operands
- **AND** it does not start the resident monitor

### Requirement: go65 loads assembly files into the machine
When `go65` is given one or more paths, it MUST assemble each file in order into the same 64KiB map. A path it cannot read or assemble MUST be reported as an error and MUST leave the processor unchanged for that failed assemble.

#### Scenario: Load hello.asm
- **WHEN** `go65` is given `examples/hello.asm`
- **THEN** that source is assembled into memory at its origin

#### Scenario: Bad source
- **WHEN** a listed file cannot be assembled
- **THEN** `go65` reports the error
- **AND** it does not start the resident monitor

### Requirement: go65 executes loaded files then enters the monitor at the stop PC
After successful loads, `go65` MUST execute from the first file origin, or from `$0C00` when no origin was set. When that run stops, it MUST start the resident monitor. The monitor register display MUST show the program counter where execution stopped, not a forced `$F000` unless that is where it stopped.

#### Scenario: hello.asm then monitor
- **WHEN** `go65` is given `examples/hello.asm`
- **THEN** it executes the loaded program
- **AND** when that run completes it starts the resident monitor
- **AND** the register PC is the address where execution stopped
