# godog-bdd Specification

## Purpose

Keeps Gherkin feature files as executable processor and hex-monitor scenarios, run by a Go Cucumber runner against the public Go APIs.

## Requirements

### Requirement: Features live as Gherkin
The repository MUST include Gherkin files under `features/` that restore the Node-era scenarios for zero-page load/store, index registers, indexed load/store, arithmetic and binary, register transfers, jump, and the hex monitor.

#### Scenario: Feature files present
- **WHEN** a reader opens `features/`
- **THEN** those seven feature names exist
- **AND** they use Given/When/Then scenario text, not Go test functions

### Requirement: Steps drive the Go processor
Execute-bytes scenarios MUST use a reset `cpu.New` processor and `ExecuteBytes` / `ParseHexBytes`. They MUST NOT start a monitor session.

#### Scenario: Stored value loads back
- **GIVEN** a reset processor
- **WHEN** the hex bytes `A9 42 85 10 A9 00 A5 10` execute
- **THEN** A is `$42`
- **AND** memory `$0010` is `$42`

### Requirement: Monitor scenarios type into firmware
Hex-monitor and GO scenarios MUST create a computer, type the command line through RDKEY (ending with return), and assert COUT text, memory, and registers. They MUST NOT parse monitor syntax in the step host.

#### Scenario: Deposit does not run
- **GIVEN** a computer at the `*` prompt
- **WHEN** the operator types `800: A9 42` and return
- **THEN** memory `$0800` is `$A9`
- **AND** A is still `$00`

### Requirement: Godog runs through go test
A documented Make target MUST run the Gherkin suite with Godog via `go test` and MUST exit non-zero when a scenario fails.

#### Scenario: Failing scenario
- **WHEN** a Then step does not match
- **THEN** `make bdd` exits non-zero
