# 142. Rust is the only host

Date: 2026-12-24

## Status

Accepted. Supersedes ADR 0133, and what was left of ADR 0043, 0046, 0047, 0055 and 0102. Changes the table of ADR 0080 and 0081.

## Context

ADR 0133 ported the host to Rust beside the Go version, with Go to be removed at the end. Everything is in both now: the two programs gave equal results in every run compared, and both passed the 365 scenarios and the same c-testsuite tests. Until Go goes, every change is written twice.

## Decision

- **Go is removed**: `cmd/`, `internal/`, the Go files in `rom/`, `features/` and `scripts/`, the copy of go-mp3, and the pins of Go and golangci-lint. `go65` is the Rust program. Its options, output and files are unchanged. Each Go test was matched with a Rust one first.
- **The comparison goes too.** The trace programs print digests that need a second host to mean anything. Rejected: recording the digests, because every change of the ROM would change them and none would say what broke. Commit `6561613` is the last with both hosts.
- **Three gates, named for what they check**, not for a language: `make test` (90% of lines covered, and the C examples), `make lint` (rustfmt and clippy) and `make bdd` (the features, and the c-testsuite if it has been fetched). `make check` runs the parts of all three at once, and the commit hook uses it when it needs all three. Rejected: keeping one gate `rust`.
- **The table of the gates**: `features/` selects `bdd`; `rom/`, `include/`, `examples/`, `lib/` and `tools/` select `test` and `bdd`; docs and agent files select none; everything else selects all three.
- **CI has the jobs `test`, `lint` and `bdd`** beside `changes`. `test` also requires the functional test and `bdd` the c-testsuite. The ruleset of `main` has to name these jobs.
- **Test data is in the crate that it belongs to**: `crates/cc/testdata`, `crates/cpu/testdata`, `crates/sound/testdata`.
- **The tests of the shell scripts are Rust tests**, in `crates/testroot`. Rejected: `bats`, which CI does not have.

## Consequences

- Contributors need one toolchain. A window needs no headers on Linux but those of ALSA.
- A change is written once. Nothing checks it against a second version, so a test has to.
- Some error texts still read as Go's standard library words them, such as `open x: no such file or directory`. They are part of the output, and tests pin them.
- Earlier ADRs name Go packages. The crate with the last part of the name has the code.
