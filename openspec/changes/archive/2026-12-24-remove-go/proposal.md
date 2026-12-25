# Proposal

## Why

Step 9, the last of the port to Rust (ADR 0133). The Rust host does everything the Go one does and passes the same tests, features and c-testsuite. Two hosts mean that every change is written twice.

## What Changes

- **BREAKING** for contributors: Go goes: `cmd/`, `internal/`, `rom/*.go`, `features/*_test.go`, `scripts/*_test.go`, `third_party/go-mp3`, the module files, the linter's configuration and both pins. `go65` is the Rust program, with the same options and output.
- The comparison with Go goes with it: `make parity`, the trace programs of both languages, and the crate `trace`.
- `make test`, `make lint` and `make bdd` check the Rust code. `make check` runs all three at once. `make rust` goes.
- The pull request checks are `changes`, `test`, `lint` and `bdd`.
- Test data moves to the crates that use it.
- `README.md`, `AGENTS.md`, `docs/`, the specs, the startup screen and the deck say what is there now.

The name `go65` stays; giving the runner another one is the next item of the backlog.

## Capabilities

### New Capabilities

- `host`: what `go65` does; from `go-host` and `host-parity`.
- `processor`: the public processor; from `go-processor` and `host-parity`.
- `features`: the Gherkin scenarios and their runner; from `godog-bdd` and `host-parity`.

### Modified Capabilities

- `go-host`, `go-processor`, `godog-bdd`, `host-parity`: removed.
- `pull-request-checks`, `project-readme`, `c-testsuite`, `processor-modules`, `repository-review`, `copyright-audit`: they name Go or its files.

## Impact

About 40,000 lines of Go. The ruleset of `main` requires the checks `go-unit-tests`, `go-lint` and `godog`, which no longer run: a repository admin has to change it before this can merge.
