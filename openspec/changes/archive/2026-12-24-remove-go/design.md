# Design

## Context

The Go tests were read against the Rust ones, package by package. Each behavior has a Rust test, often one for several Go tests. Two paths have none because they were not ported (ADR 0138): `Exec` and `Load` of `osfs` that write into memory.

## Decisions

### 1. The traces go too

They print digests that mean nothing without a second host. Recorded digests would change with every edit of the ROM, and say only that something changed. The tests, the functional test, the features and the c-testsuite stay. The commit before this one has both hosts, for whoever wants to compare again.

### 2. Gates keep their names

`test` (coverage, C examples), `lint` (rustfmt, clippy) and `bdd` (features, c-testsuite if fetched) are what the docs, the hook and people already use. `make check` runs their parts at once, and the hook uses it when all three are chosen. Rejected: one gate `rust`, which would make a change of a feature file wait for clippy, and has a language in its name.

| Changed | Gates |
| --- | --- |
| docs, OpenSpec and agent files | none |
| `crates/`, `Cargo.*`, `mise.toml`, `Makefile` | all |
| `rom/`, `include/`, `examples/`, `lib/`, `tools/` | `test bdd` |
| `features/` | `bdd` |
| anything else | all |

### 3. Tests of the shell scripts are Rust tests

In `crates/testroot/tests`. `bats` is pinned, but CI does not have it.

### 4. CI

Jobs `test`, `lint` and `bdd`, each with its own cache of `target`. `test` also fetches the functional test and requires it, `bdd` the c-testsuite.
