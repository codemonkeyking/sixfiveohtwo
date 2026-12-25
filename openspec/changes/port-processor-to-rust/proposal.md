# Proposal

## Why

All host code (about 10,000 lines of Go in `cmd/` and `internal/`, and 27,000 lines of tests) is to move to Rust. That is too much for one change, so it goes as a series in which the simulator works after every step. This is the first: it settles how the port is done, sets up Rust, and ports the processor, which everything else needs and which is the easiest part to prove right.

## What Changes

- Rust 1.100.1 is pinned beside Go in `mise.toml`, with a Cargo workspace at the root.
- A Rust processor crate does what `internal/cpu` does: the same operations, 151 opcodes, cycle counts, stops, IRQ, listings and error texts. It has no dependencies outside the standard library.
- `internal/cpu`'s tests are ported with it, including the cycle table and Klaus Dormann's functional test.
- A parity check runs the Go and Rust processors on the same inputs and fails on the first difference.
- A new `rust` gate (format, lint, tests with 90% line coverage, parity) runs before commits and as a pull-request check, for the files that can affect it.
- ADR 0133 records the strategy: both versions side by side until Rust can do everything, what "identical" means for each kind of output, the crates for later steps, and the order of the steps. ADR 0134 records the shape of the Rust processor's API.
- `docs/backlog.md` lists the remaining steps, each to be proposed on its own.

`go65` stays the Go program and does not change for its users. Nothing in Go is removed.

Out of scope: every other package, any program that runs the simulator in Rust, the window, sound, Godog, and any change to 6502 or C code.

## Capabilities

### New Capabilities

- `host-parity`: while the host exists in two languages, both do the same on the same inputs, and a check shows it. This change covers the processor; later steps add their part.

### Modified Capabilities

- `pull-request-checks`: a Rust check joins the three Go checks, and is chosen by the changed files as they are.

## Impact

- New: `Cargo.toml`, `Cargo.lock`, `crates/cpu/`, `internal/parity/cputrace/` (the Go side of the parity check), ADRs 0133 and 0134.
- Changed: `mise.toml`, `Makefile`, `.gitignore`, `scripts/gates.sh` and its test, `.github/workflows/pull-request-checks.yml`, `AGENTS.md`, `README.md`, `docs/adr/README.md`, the status of ADR 0042, the deck slides `glance`, `arch` and `next`.
- Tools: contributors need Rust and `cargo-llvm-cov` 0.9.4; `mise install` gets both.
- Until the port ends, a change to the Go processor must be made in Rust too, or the gate fails.
