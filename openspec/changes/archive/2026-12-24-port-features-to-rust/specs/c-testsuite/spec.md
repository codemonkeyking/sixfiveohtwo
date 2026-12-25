# Spec Delta

## ADDED Requirements

### Requirement: Both hosts run the suite
The Go host and the Rust host MUST both run the C89 tests against the one skip list. `make rust-c-testsuite` MUST fetch the suite and fail if its files are missing.

#### Scenario: Same counts
- **WHEN** `make c-testsuite` and `make rust-c-testsuite` run
- **THEN** both report the same numbers of passed, skipped and failed tests
