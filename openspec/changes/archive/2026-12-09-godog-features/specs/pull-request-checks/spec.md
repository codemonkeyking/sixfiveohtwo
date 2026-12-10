# Spec Delta

## ADDED Requirements

### Requirement: Godog features must pass
A pull-request check MUST pass only when the documented Godog command exits 0 on every scenario under `features/`.

#### Scenario: Passing Godog
- **WHEN** the Godog command exits 0 on the pull request commit
- **THEN** the Godog check passes

#### Scenario: Failing Godog
- **WHEN** the Godog command exits non-zero on the pull request commit
- **THEN** the Godog check fails

## MODIFIED Requirements

### Requirement: A pull request runs four checks
Opening or updating a pull request into `main` MUST start Go unit tests with coverage, Go lint and format, and Godog features. Each check MUST be reported on the pull request.

#### Scenario: Checks start for a new pull request
- **WHEN** a pull request targeting `main` is opened
- **THEN** the pull request shows Go unit-test, Go lint, and Godog checks

#### Scenario: Checks restart when the pull request changes
- **WHEN** new commits are pushed to an open pull request targeting `main`
- **THEN** all of those checks run again

### Requirement: The same checks run locally
The repository MUST provide commands that run Go tests with coverage, `gofmt`, `golangci-lint`, and Godog on a developer machine with the same pass and fail results as the pull request.

#### Scenario: Local commands match the pull request
- **WHEN** a developer runs the documented Go check commands on a commit
- **THEN** each command exits 0 only when the matching pull-request check would pass
