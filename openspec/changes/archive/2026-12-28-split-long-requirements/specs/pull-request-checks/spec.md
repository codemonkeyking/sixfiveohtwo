# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A pull request runs three checks`
- TO: `### Requirement: A pull request runs its checks`

## MODIFIED Requirements

### Requirement: The same checks run locally
`make test`, `make lint`, `make bdd` and `make specs` MUST give the same result as the checks of the same names, and `make check` MUST run all four.

#### Scenario: Local commands match the pull request
- **WHEN** a developer runs one of these commands on a commit
- **THEN** it exits 0 only when the matching check would pass

### Requirement: Doubt runs every check
All four checks MUST run when the pull request changes the workflow or `scripts/`, changes a file the table does not recognize, is a push to `main`, or when the changed-file list cannot be read.

#### Scenario: Workflow change
- **WHEN** a pull request changes `.github/workflows/pull-request-checks.yml`
- **THEN** all four checks run

#### Scenario: Changed-file list unavailable
- **WHEN** the step that lists changed files fails
- **THEN** all four checks run

### Requirement: A pull request runs its checks
Opening or updating a pull request into `main` MUST start the checks `test`, `lint`, `bdd` and `specs`, except that a check MUST be skipped when no changed file can affect it. A skipped check MUST be reported as skipped, not failed.

#### Scenario: Change to the code
- **WHEN** a pull request changes only files under `crates/`
- **THEN** `test`, `lint` and `bdd` run and `specs` is skipped

#### Scenario: New commits
- **WHEN** new commits are pushed to an open pull request
- **THEN** the checks are chosen again from the full set of files it changes

### Requirement: Failing checks block the merge
The ruleset of `main` MUST require `test`, `lint` and `bdd`, by their names in the workflow, and MAY require `macos` and `specs`. A skipped check MUST NOT block.

#### Scenario: One check fails
- **WHEN** a required check fails
- **THEN** GitHub does not offer the merge without an override

### Requirement: The changed files choose the checks
The checks to run MUST be chosen from the files the pull request changes, with the table that the local commit gates use. Files of documentation and agents (`docs/`, `.agents/`, `.claude/`, `README.md`, `AGENTS.md`) MUST need no check, and files in `openspec/` only `specs`. A pull request that changes only 6502, C or tool files MUST run `test` and `bdd` and MAY skip the others. One that changes only `features/` MUST run `bdd` and MAY skip the others.

#### Scenario: Docs-only pull request
- **WHEN** a pull request changes only files under `docs/`
- **THEN** all four checks are skipped
- **AND** the pull request is not blocked by them

#### Scenario: 6502 pull request
- **WHEN** a pull request changes only `rom/kernal.asm`
- **THEN** `test` and `bdd` run

#### Scenario: Pull request with a change of the specs
- **WHEN** a pull request changes only files under `openspec/` and `docs/`
- **THEN** `specs` runs and the other three are skipped

## ADDED Requirements

### Requirement: Specs must pass the strict check
The check `specs` MUST pass only when every spec and every open change passes the strict check of the OpenSpec version that the repository pins. Archived changes MUST NOT be checked.

#### Scenario: A long requirement
- **WHEN** the text of a requirement in `openspec/specs/` is longer than 500 characters
- **THEN** the check `specs` fails and names the spec

#### Scenario: Another version of OpenSpec
- **WHEN** `make specs` finds no `openspec`, or one of another version
- **THEN** it fails and says which version to install and how
