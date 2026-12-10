# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: go65 executes loaded files then enters the monitor at the stop PC`
- TO: `### Requirement: go65 executes loaded files then exits`

## MODIFIED Requirements

### Requirement: go65 executes loaded files then exits
After successful loads, `go65` MUST execute from the first file origin, or from `$0C00` when no origin was set. When that run stops, it MUST exit without starting the resident monitor.

#### Scenario: hello.asm then exit
- **WHEN** `go65` is given `examples/hello.asm`
- **THEN** it executes the loaded program
- **AND** when that run completes it does not start the resident monitor
