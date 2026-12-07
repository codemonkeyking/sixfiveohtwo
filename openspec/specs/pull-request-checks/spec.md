# pull-request-checks Specification

## Purpose

Stops a pull request from merging when the unit tests, behavior scenarios, JSLint, or the dependency audit fail.

## Requirements

### Requirement: A pull request runs four checks
Opening or updating a pull request into `main` MUST start four checks: unit tests, behavior tests, JSLint, and dependency audit. Each check MUST be reported on the pull request.

#### Scenario: Checks start for a new pull request
- **WHEN** a pull request targeting `main` is opened
- **THEN** the pull request shows a unit-test check, a behavior-test check, a JSLint check, and a dependency-audit check

#### Scenario: Checks restart when the pull request changes
- **WHEN** new commits are pushed to an open pull request targeting `main`
- **THEN** all four checks run again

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
- **WHEN** any one of the four checks fails
- **THEN** that check is reported as failed
- **AND** the repository has no ruleset that blocks merging into `main`

#### Scenario: Every check passes
- **WHEN** the unit-test, behavior-test, JSLint, and dependency-audit checks have all passed
- **THEN** each check is reported as passed
- **AND** the repository still has no ruleset for these checks

### Requirement: The same checks run locally
The repository MUST provide commands that run the unit tests, the behavior tests, JSLint, and `npm audit` on a developer machine with the same pass and fail results as the pull request.

#### Scenario: Local commands match the pull request
- **WHEN** a developer runs the documented unit-test, behavior-test, JSLint, and audit commands on a commit
- **THEN** each command exits 0 only when the matching pull-request check would pass
