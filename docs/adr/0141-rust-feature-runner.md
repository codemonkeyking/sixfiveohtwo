# 141. The features and the c-testsuite on the Rust host, with a reader of our own

Date: 2026-12-24

## Status

Accepted. Extends ADR 0133. Replaces the choice of ADR 0043 for the Rust host, and adds to ADR 0092.

## Context

Step 8 of the port: the 365 scenarios of `features/` and the C89 tests of the c-testsuite have to test the Rust host before Go is removed. ADR 0133 planned the `cucumber` crate for it.

## Decision

- **A crate `features`** has the runner, the steps and the c-testsuite. The feature files and the skip list are shared with Go.
- **We read the feature files ourselves, instead of with `cucumber`.** `cucumber` 0.23 brings 148 packages, and runs scenarios as futures on one thread. Ours only compute, so it would need several processes, as Godog does. Its parser alone, `gherkin` 0.16, brings 64. The files use a small part of the language: `Feature`, `Background`, `Scenario`, `Scenario Outline` with `Examples`, steps and doc strings. Any other line is an error. Tags, rules and tables for steps have to be added to the reader when a file needs them.
- **Parity compares the reading.** `featuretrace` prints every scenario, step and doc string, in Go with the parser that Godog uses.
- **Scenarios run on threads,** one for each core. The steps use absolute paths, not the working directory. The Go version needs processes for this (ADR 0102).
- **A step has to match exactly one pattern** of a table, and fails by a panic. The report names the file, line, scenario and step.
- **It is part of the `rust` gate,** optimized and without coverage, as `crates/examples`. So a change in `features/` or `tools/` selects that gate too. The c-testsuite runs there if it has been fetched. `make rust-c-testsuite` fetches and requires it, also in CI.

## Consequences

- Godog stays until Go goes. A new step is written twice until then.
- The scenarios take about 25 s instead of 42 s, and the c-testsuite 5 s instead of 38 s, on a Mac with ten cores.
- `FEATURES=text cargo test --release -p go65-features --test features` runs the scenarios whose file and name hold the text.
- The Go module `gherkin`, which Godog brings, is now a direct dependency, for `featuretrace` only.
