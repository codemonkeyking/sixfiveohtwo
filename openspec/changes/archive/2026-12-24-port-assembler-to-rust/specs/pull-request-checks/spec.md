# Spec Delta

## MODIFIED Requirements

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
