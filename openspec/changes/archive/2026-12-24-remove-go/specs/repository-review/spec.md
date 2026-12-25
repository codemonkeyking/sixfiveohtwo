# Spec Delta

## MODIFIED Requirements

### Requirement: The review covers the whole repository
The review MUST cover each crate, each ROM source in `rom/`, the examples, the features, and the unit tests. The report MUST say which of these it covered.

#### Scenario: Every area is accounted for
- **WHEN** the report's coverage list is compared with the repository layout
- **THEN** no crate, ROM source, or examples directory is missing from it

### Requirement: Demonstrable defects have a pinned test
For each finding that a test can show, the repository MUST contain a test that fails on the defect, ignored with a reason that names the finding. The default `make test`, `make lint`, and `make bdd` MUST still pass.

#### Scenario: Skipped reproduction
- **GIVEN** a finding with a reproduction test
- **WHEN** `make test` runs
- **THEN** the test is reported ignored with the finding's id
- **AND** the run passes
