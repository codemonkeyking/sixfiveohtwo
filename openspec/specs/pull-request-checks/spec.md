# pull-request-checks Specification

## Purpose

Stops a pull request from merging when the Go unit tests or Go lint fail.

## Requirements

### Requirement: A pull request runs four checks
Opening or updating a pull request into `main` MUST start Go unit tests with coverage, Go lint and format, Godog features, and the Rust check, except that a check MUST be skipped when every changed file is one that the check cannot be affected by. Each check MUST be reported on the pull request, and a skipped check MUST be reported as skipped, not failed.

#### Scenario: Checks start for a new pull request
- **WHEN** a pull request targeting `main` is opened with a change to a Go file
- **THEN** the pull request shows Go unit-test, Go lint, and Godog checks, all run

#### Scenario: Checks start for a Rust change
- **WHEN** a pull request targeting `main` is opened with a change to a file under `crates/` only
- **THEN** the Rust check runs
- **AND** the Go unit-test, Go lint, and Godog checks are reported as skipped

#### Scenario: Checks restart when the pull request changes
- **WHEN** new commits are pushed to an open pull request targeting `main`
- **THEN** the checks are chosen again from the full set of files the pull request changes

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
The repository MUST provide commands that run Go tests with coverage, `gofmt`, `golangci-lint`, Godog, and the Rust check on a developer machine with the same pass and fail results as the pull request.

#### Scenario: Local commands match the pull request
- **WHEN** a developer runs the documented check commands on a commit
- **THEN** each command exits 0 only when the matching pull-request check would pass

### Requirement: Checks follow the changed files
The checks to run MUST be chosen from the files the pull request changes, using the same file table as the local commit gates. A pull request that changes only documentation or agent files (`docs/`, `openspec/`, `.agents/`, `.claude/`, `README.md`, `AGENTS.md`) MUST run no check. A pull request that changes only 6502, C, feature, or tool files MUST run the unit-test, Godog and Rust checks and MAY skip lint.

#### Scenario: Docs-only pull request
- **WHEN** a pull request changes only files under `docs/`
- **THEN** the unit-test, lint, Godog, and Rust checks are skipped
- **AND** the pull request is not blocked by them

#### Scenario: Go pull request
- **WHEN** a pull request changes a file under `internal/` outside the processor
- **THEN** the unit-test, lint, and Godog checks run

#### Scenario: 6502 pull request
- **WHEN** a pull request changes only `rom/kernal.asm`
- **THEN** the unit-test, Godog and Rust checks run

### Requirement: Doubt runs every check
All four checks MUST run when the pull request changes the workflow or `scripts/`, changes a file the table does not recognize, is a push to `main`, or when the changed-file list cannot be read.

#### Scenario: Workflow change
- **WHEN** a pull request changes `.github/workflows/pull-request-checks.yml`
- **THEN** all four checks run

#### Scenario: Changed-file list unavailable
- **WHEN** the step that lists changed files fails
- **THEN** all four checks run

### Requirement: Rust checks must pass
A pull-request check MUST pass only when the documented Rust command exits 0: the Rust code is formatted, the linter reports nothing, the tests pass with at least 90% of lines covered, every scenario under `features/` and the c-testsuite pass on the Rust host, and the parity check finds no difference from Go, the functional test included.

#### Scenario: Passing Rust
- **WHEN** the Rust command exits 0 on the pull request commit
- **THEN** the Rust check passes

#### Scenario: Parity broken from the Go side
- **WHEN** a pull request changes what the Go processor does and not the Rust one
- **THEN** the Rust check fails

### Requirement: The Rust check follows the changed files
A pull request that changes only Rust files (`crates/`, `Cargo.toml`, `Cargo.lock`) MUST run the Rust check and MAY skip the Go checks. A change to a Go package that has a Rust version MUST run all four checks.

#### Scenario: Go processor pull request
- **WHEN** a pull request changes a file under `internal/cpu/`
- **THEN** all four checks run
