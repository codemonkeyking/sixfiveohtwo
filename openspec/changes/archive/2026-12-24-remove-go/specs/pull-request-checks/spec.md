# Spec Delta

## ADDED Requirements

### Requirement: A pull request runs three checks
Opening or updating a pull request into `main` MUST start the checks `test`, `lint` and `bdd`, except that a check MUST be skipped when no changed file can affect it. A skipped check MUST be reported as skipped, not failed.

#### Scenario: Change to the code
- **WHEN** a pull request changes a file under `crates/`
- **THEN** all three checks run

#### Scenario: New commits
- **WHEN** new commits are pushed to an open pull request
- **THEN** the checks are chosen again from the full set of files it changes

### Requirement: Tests must pass
The check `test` MUST pass only when all tests pass with at least 90% of lines covered, the tests of the C examples and the functional test included.

#### Scenario: Failing test
- **WHEN** a test fails on the pull request commit
- **THEN** the check `test` fails

### Requirement: Lint and format must pass
The check `lint` MUST pass only when the code is formatted and the linter reports nothing.

#### Scenario: Unformatted file
- **WHEN** a file is not formatted
- **THEN** the check `lint` fails

### Requirement: Features must pass
The check `bdd` MUST pass only when every scenario under `features/` passes and the c-testsuite agrees with its skip list.

#### Scenario: Failing scenario
- **WHEN** a scenario fails on the pull request commit
- **THEN** the check `bdd` fails

### Requirement: Failing checks block the merge
The ruleset of `main` MUST require every check, by its name in the workflow. A skipped check MUST NOT block.

#### Scenario: One check fails
- **WHEN** one check fails
- **THEN** GitHub does not offer the merge without an override

### Requirement: The changed files choose the checks
The checks to run MUST be chosen from the files the pull request changes, with the table that the local commit gates use. A pull request that changes only documentation or agent files (`docs/`, `openspec/`, `.agents/`, `.claude/`, `README.md`, `AGENTS.md`) MUST run no check. One that changes only 6502, C or tool files MUST run `test` and `bdd` and MAY skip `lint`. One that changes only `features/` MUST run `bdd` and MAY skip the others.

#### Scenario: Docs-only pull request
- **WHEN** a pull request changes only files under `docs/`
- **THEN** all three checks are skipped
- **AND** the pull request is not blocked by them

#### Scenario: 6502 pull request
- **WHEN** a pull request changes only `rom/kernal.asm`
- **THEN** `test` and `bdd` run

## MODIFIED Requirements

### Requirement: The same checks run locally
`make test`, `make lint` and `make bdd` MUST give the same result as the checks of the same names, and `make check` MUST run all three.

#### Scenario: Local commands match the pull request
- **WHEN** a developer runs one of these commands on a commit
- **THEN** it exits 0 only when the matching check would pass

### Requirement: Doubt runs every check
All three checks MUST run when the pull request changes the workflow or `scripts/`, changes a file the table does not recognize, is a push to `main`, or when the changed-file list cannot be read.

#### Scenario: Workflow change
- **WHEN** a pull request changes `.github/workflows/pull-request-checks.yml`
- **THEN** all three checks run

#### Scenario: Changed-file list unavailable
- **WHEN** the step that lists changed files fails
- **THEN** all three checks run

## REMOVED Requirements

### Requirement: A pull request runs four checks
**Reason**: Go is removed.
**Migration**: See the checks `test`, `lint` and `bdd`.

### Requirement: Go unit tests must pass
**Reason**: Go is removed.
**Migration**: See the checks `test`, `lint` and `bdd`.

### Requirement: Go lint and format must pass
**Reason**: Go is removed.
**Migration**: See the checks `test`, `lint` and `bdd`.

### Requirement: Godog features must pass
**Reason**: Go is removed.
**Migration**: See the checks `test`, `lint` and `bdd`.

### Requirement: Rust checks must pass
**Reason**: Go is removed.
**Migration**: See the checks `test`, `lint` and `bdd`.

### Requirement: The Rust check follows the changed files
**Reason**: Go is removed.
**Migration**: See the checks `test`, `lint` and `bdd`.

### Requirement: A failing check is reported and does not gate the merge
**Reason**: The repository has a ruleset ([ADR 0006](../../../docs/adr/0006-require-pull-request-checks.md)).
**Migration**: See "Failing checks block the merge".

### Requirement: Checks follow the changed files
**Reason**: Its table named Go files.
**Migration**: See "The changed files choose the checks".
