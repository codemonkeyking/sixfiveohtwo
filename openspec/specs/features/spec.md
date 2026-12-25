# features Specification

## Purpose

Keeps Gherkin feature files as executable scenarios for the processor, the monitor, the shell and the programs.

## Requirements

### Requirement: Features live as Gherkin
The repository MUST include Gherkin files under `features/` for zero-page load/store, index registers, indexed load/store, arithmetic and binary, register transfers, jump, and the hex monitor.

#### Scenario: Feature files present
- **WHEN** a reader opens `features/`
- **THEN** those seven feature names exist
- **AND** they use Given/When/Then scenario text, not test functions

### Requirement: Steps drive the processor
Execute-bytes scenarios MUST use a reset processor and its public operations. They MUST NOT start a monitor session.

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

### Requirement: Every scenario passes
`make bdd` MUST run every scenario under `features/` and MUST exit non-zero when one fails. A step that the runner does not know MUST fail its scenario.

#### Scenario: Failing step
- **WHEN** a step does not hold
- **THEN** `make bdd` exits non-zero and names the file, the scenario and the step

#### Scenario: Unknown line
- **WHEN** a feature file holds a line that the runner does not know
- **THEN** the run fails and names the file and the line
