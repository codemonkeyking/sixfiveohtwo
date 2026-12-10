# pull-request-checks Specification

## Purpose

Stops a pull request from merging when the Go unit tests or Go lint fail.

## Requirements

### Requirement: A pull request runs four checks
Opening or updating a pull request into `main` MUST start Go unit tests with coverage, Go lint and format, and Godog features. Each check MUST be reported on the pull request.

#### Scenario: Checks start for a new pull request
- **WHEN** a pull request targeting `main` is opened
- **THEN** the pull request shows Go unit-test, Go lint, and Godog checks

#### Scenario: Checks restart when the pull request changes
- **WHEN** new commits are pushed to an open pull request targeting `main`
- **THEN** all of those checks run again

### Requirement: Go unit tests must pass
A pull-request check MUST pass only when the documented Go test command exits 0 with coverage at or above 90% statements on the processor, host, assembler, load, and launch packages.

#### Scenario: Passing Go tests
- **WHEN** the Go test command exits 0 on the pull request commit
- **THEN** the Go unit-test check passes

#### Scenario: Failing Go tests
- **WHEN** the Go test command exits non-zero on the pull request commit
- **THEN** the Go unit-test check fails

### Requirement: Go lint and format must pass
A pull-request check MUST pass only when `gofmt` reports no diffs and `golangci-lint` reports no problems for the Go packages.

#### Scenario: Clean Go
- **WHEN** `gofmt` is clean and `golangci-lint` reports no problems
- **THEN** the Go lint check passes

#### Scenario: A Go lint problem
- **WHEN** `gofmt` reports a diff or `golangci-lint` reports a problem
- **THEN** the Go lint check fails

### Requirement: A failing check is reported and does not gate the merge
A failing command MUST fail its check on the pull request. This private repository MUST NOT add a ruleset for these checks while GitHub requires a paid plan to create one. The checks remain visible on the pull request.

#### Scenario: One check fails
- **WHEN** any one of the Go checks fails
- **THEN** that check is reported as failed
- **AND** the repository has no ruleset that blocks merging into `main`

#### Scenario: Every check passes
- **WHEN** the Go unit-test and Go lint checks have all passed
- **THEN** each check is reported as passed
- **AND** the repository still has no ruleset for these checks

### Requirement: Godog features must pass
A pull-request check MUST pass only when the documented Godog command exits 0 on every scenario under `features/`.

#### Scenario: Passing Godog
- **WHEN** the Godog command exits 0 on the pull request commit
- **THEN** the Godog check passes

#### Scenario: Failing Godog
- **WHEN** the Godog command exits non-zero on the pull request commit
- **THEN** the Godog check fails

### Requirement: The same checks run locally
The repository MUST provide commands that run Go tests with coverage, `gofmt`, `golangci-lint`, and Godog on a developer machine with the same pass and fail results as the pull request.

#### Scenario: Local commands match the pull request
- **WHEN** a developer runs the documented Go check commands on a commit
- **THEN** each command exits 0 only when the matching pull-request check would pass
