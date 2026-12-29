# pull-request-checks Specification

## Purpose

Stops a pull request from merging when the tests, the lint or the features fail.

## Requirements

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

### Requirement: The app builds on macOS
The check `macos` MUST run on Apple silicon whenever `lint` runs, and MUST pass only when clippy reports nothing for the whole workspace there, the tests of the app's contents pass, and `make dmg` builds the disk image.

#### Scenario: Code that only macOS compiles
- **WHEN** a pull request breaks `crates/window/src/dock.rs`
- **THEN** the check `macos` fails

### Requirement: Actions are pinned
The workflow MUST name every action by the hash of a commit.

#### Scenario: A moved tag
- **WHEN** the owner of an action moves its tag
- **THEN** the checks still run the commit they ran before

### Requirement: Jobs without a runner start again
When a run of the checks fails and no job that failed had begun a step, its failed jobs MUST be started again, at most twice for a run. When a job failed after it began, nothing MUST be started again. What decides this MUST be the code of `main`, not of the pull request.

#### Scenario: No macOS runner
- **WHEN** `macos` is cancelled without a step and the other jobs pass
- **THEN** `macos` starts again and the others do not

#### Scenario: A test fails too
- **WHEN** `test` fails in a step and `macos` got no runner
- **THEN** nothing starts again

### Requirement: Specs must pass the strict check
The check `specs` MUST pass only when every spec and every open change passes the strict check of the OpenSpec version that the repository pins. Archived changes MUST NOT be checked.

#### Scenario: A long requirement
- **WHEN** the text of a requirement in `openspec/specs/` is longer than 500 characters
- **THEN** the check `specs` fails and names the spec

#### Scenario: Another version of OpenSpec
- **WHEN** `make specs` finds no `openspec`, or one of another version
- **THEN** it fails and says which version to install and how
