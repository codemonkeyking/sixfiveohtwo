## MODIFIED Requirements

### Requirement: A pull request runs four checks
Opening or updating a pull request into `main` MUST start Go unit tests with coverage, Go lint and format, and Godog features, except that a check MUST be skipped when every changed file is one that the check cannot be affected by. Each check MUST be reported on the pull request, and a skipped check MUST be reported as skipped, not failed.

#### Scenario: Checks start for a new pull request
- **WHEN** a pull request targeting `main` is opened with a change to a Go file
- **THEN** the pull request shows Go unit-test, Go lint, and Godog checks, all run

#### Scenario: Checks restart when the pull request changes
- **WHEN** new commits are pushed to an open pull request targeting `main`
- **THEN** the checks are chosen again from the full set of files the pull request changes

## ADDED Requirements

### Requirement: Checks follow the changed files
The checks to run MUST be chosen from the files the pull request changes, using the same file table as the local commit gates. A pull request that changes only documentation or agent files (`docs/`, `openspec/`, `.agents/`, `.claude/`, `README.md`, `AGENTS.md`) MUST run no Go check. A pull request that changes only 6502, C, feature, or tool files MUST run the unit-test and Godog checks and MAY skip lint.

#### Scenario: Docs-only pull request
- **WHEN** a pull request changes only files under `docs/`
- **THEN** the unit-test, lint, and Godog checks are skipped
- **AND** the pull request is not blocked by them

#### Scenario: Go pull request
- **WHEN** a pull request changes a file under `internal/`
- **THEN** all three checks run

### Requirement: Doubt runs every check
All three checks MUST run when the pull request changes the workflow or `scripts/`, changes a file the table does not recognize, is a push to `main`, or when the changed-file list cannot be read.

#### Scenario: Workflow change
- **WHEN** a pull request changes `.github/workflows/pull-request-checks.yml`
- **THEN** all three checks run

#### Scenario: Changed-file list unavailable
- **WHEN** the step that lists changed files fails
- **THEN** all three checks run
