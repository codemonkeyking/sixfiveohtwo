# Spec Delta

## MODIFIED Requirements

### Requirement: Rust checks must pass
A pull-request check MUST pass only when the documented Rust command exits 0: the Rust code is formatted, the linter reports nothing, the tests pass with at least 90% of lines covered, every scenario under `features/` and the c-testsuite pass on the Rust host, and the parity check finds no difference from Go, the functional test included.

#### Scenario: Passing Rust
- **WHEN** the Rust command exits 0 on the pull request commit
- **THEN** the Rust check passes

#### Scenario: Parity broken from the Go side
- **WHEN** a pull request changes what the Go processor does and not the Rust one
- **THEN** the Rust check fails
