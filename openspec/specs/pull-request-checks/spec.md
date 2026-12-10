# pull-request-checks Specification

## Purpose

Stops a pull request from merging when the unit tests, behavior scenarios, JSLint, or the dependency audit fail.

## Requirements

### Requirement: A pull request runs four checks
Opening or updating a pull request into `main` MUST start the Node checks (unit tests, behavior tests, JSLint, dependency audit) and the Go checks (unit tests with coverage, lint and format). Each check MUST be reported on the pull request.

#### Scenario: Checks start for a new pull request
- **WHEN** a pull request targeting `main` is opened
- **THEN** the pull request shows Node unit-test, behavior-test, JSLint, and dependency-audit checks
- **AND** the pull request shows Go unit-test and Go lint checks

#### Scenario: Checks restart when the pull request changes
- **WHEN** new commits are pushed to an open pull request targeting `main`
- **THEN** all of those checks run again

### Requirement: Unit tests must pass
The unit-test check MUST pass only when `npm test` exits 0. A non-zero exit MUST fail the check.

#### Scenario: Passing unit tests
- **WHEN** `npm test` exits 0 on the pull request commit
- **THEN** the unit-test check passes

#### Scenario: Failing unit tests
- **WHEN** `npm test` exits non-zero on the pull request commit
- **THEN** the unit-test check fails

### Requirement: Behavior tests must pass
The behavior-test check MUST pass only when `npm run test:bdd` exits 0. A non-zero exit MUST fail the check.

#### Scenario: Passing behavior tests
- **WHEN** `npm run test:bdd` exits 0 on the pull request commit
- **THEN** the behavior-test check passes

#### Scenario: Failing behavior tests
- **WHEN** `npm run test:bdd` exits non-zero on the pull request commit
- **THEN** the behavior-test check fails

### Requirement: JSLint must pass
The JSLint check MUST pass only when JSLint reports no problems for the project's JavaScript. Any reported problem MUST fail the check.

#### Scenario: Clean JavaScript
- **WHEN** JSLint reports no problems on the pull request commit
- **THEN** the JSLint check passes

#### Scenario: A lint problem
- **WHEN** JSLint reports a problem on the pull request commit
- **THEN** the JSLint check fails

### Requirement: The dependency audit must pass
The dependency-audit check MUST pass only when `npm audit` exits 0. A reported vulnerability MUST fail the check.

#### Scenario: No vulnerabilities
- **WHEN** `npm audit` exits 0 on the pull request commit
- **THEN** the dependency-audit check passes

#### Scenario: A vulnerability is reported
- **WHEN** `npm audit` exits non-zero on the pull request commit
- **THEN** the dependency-audit check fails

### Requirement: A failing check is reported and does not gate the merge
A failing command MUST fail its check on the pull request. This private repository MUST NOT add a ruleset for these checks while GitHub requires a paid plan to create one. The checks remain visible on the pull request.

#### Scenario: One check fails
- **WHEN** any one of the Node or Go checks fails
- **THEN** that check is reported as failed
- **AND** the repository has no ruleset that blocks merging into `main`

#### Scenario: Every check passes
- **WHEN** the Node unit-test, behavior-test, JSLint, dependency-audit, Go unit-test, and Go lint checks have all passed
- **THEN** each check is reported as passed
- **AND** the repository still has no ruleset for these checks

### Requirement: The same checks run locally
The repository MUST provide commands that run the Node unit tests, behavior tests, JSLint, `npm audit`, Go tests with coverage, `gofmt`, and `golangci-lint` on a developer machine with the same pass and fail results as the pull request.

#### Scenario: Local commands match the pull request
- **WHEN** a developer runs the documented Node and Go check commands on a commit
- **THEN** each command exits 0 only when the matching pull-request check would pass

### Requirement: Go unit tests must pass
A pull-request check MUST pass only when the documented Go test command exits 0 with coverage at or above 90% statements and 80% branches (or the Go toolchain’s equivalent branch metric) on the Go processor, host, and launch packages.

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

