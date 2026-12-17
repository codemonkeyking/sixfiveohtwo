# repository-review Specification

## Purpose

Keeps a ranked, evidence-backed review of the whole repository, so defects and test gaps the coverage gate hides are recorded and pinned.

## Requirements

### Requirement: The review report ranks findings
The repository MUST contain `docs/review/repository-review.md`, listing every finding most severe first. Each finding MUST name a file and line, the evidence, its kind (defect, coverage gap, or spec/ADR mismatch), and a suggested fix.

#### Scenario: A finding is actionable
- **WHEN** a reader opens a finding
- **THEN** it names a file and line, says what is wrong and why, and proposes a fix

### Requirement: The review covers the whole repository
The review MUST cover each package under `internal/` and `cmd/go65`, each ROM source in `rom/`, the examples, the Godog features, and the unit tests. The report MUST say which of these it covered.

#### Scenario: Every area is accounted for
- **WHEN** the report's coverage list is compared with the repository layout
- **THEN** no package, ROM source, or examples directory is missing from it

### Requirement: The review looks for specific gap classes
The review MUST check: branches the statement gate hides, opcodes or flags without an edge-case test, firmware paths without a test (monitor, shell, vi, standard-I/O port), unchecked errors, address-wrap and bank-boundary errors, and code that disagrees with its spec or ADR.

#### Scenario: A class has no findings
- **WHEN** a gap class yields nothing
- **THEN** the report states that it was checked and found nothing

### Requirement: Demonstrable defects have a pinned test
For each finding that a Go test can show, the repository MUST contain a test that fails on the defect, skipped with `t.Skip` naming the finding. The default `make test`, `make lint`, and `make bdd` MUST still pass.

#### Scenario: Skipped reproduction
- **GIVEN** a finding with a reproduction test
- **WHEN** `make test` runs
- **THEN** the test is reported skipped with the finding's id
- **AND** the run passes
