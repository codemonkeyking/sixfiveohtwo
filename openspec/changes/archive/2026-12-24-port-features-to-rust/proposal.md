# Proposal

## Why

Step 8 of the port to Rust (ADR 0133). The feature files and the c-testsuite run on the Go host only. They have to test the Rust host before Go can go.

## What Changes

- A crate `features` runs every scenario of `features/` and the C89 tests of the c-testsuite on the Rust host, optimized and on all cores.
- `make rust` runs the scenarios. `make rust-c-testsuite` runs the C tests, in CI too.
- `make parity` compares how the two runners read the feature files: every scenario, step and doc string.
- A change to a feature file selects the `rust` gate too.

The Go runner stays until step 9. The feature files do not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `host-parity`: both hosts pass the same features.
- `c-testsuite`: both hosts run the suite.
- `pull-request-checks`: the Rust check runs the features and the c-testsuite.

## Impact

- New: `crates/features`, `internal/parity/featuretrace`, ADR 0141.
- Changed: `Cargo.toml`, `Cargo.lock`, `go.mod`, `Makefile`, `scripts/gates.sh`, the `rust` job, `AGENTS.md`, `README.md`, `docs/backlog.md`, the deck. No new Rust dependency.
