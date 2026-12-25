# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 4 only.

## 1. Files

- [x] 1.1 Add a test to `crates/cpu` for a device that calls a routine during a store; then change `Bus::store`. The crate's tests and `make parity` pass.
- [x] 1.2 Port the tests of `internal/osfs`; then `crates/osfs`. They pass, links out of the root included.
- [x] 1.3 Add `crates/testroot` and port the two ROM tests about `/bin/sh`. They pass.
- [x] 1.4 Port the tests of `internal/tty`; then `crates/tty`. They pass.
- [x] 1.5 Write ADR 0138 (store, console, the three packages) and list it in `docs/adr/README.md` and `AGENTS.md`. The links resolve.

## 2. Session and C

- [x] 2.1 Port the tests of `internal/monitor`; then `crates/monitor`. They pass.
- [x] 2.2 Port the tests of `internal/cc`; then `crates/cc`. They pass; `make rust` builds cc65 first. The tests of the C examples are in `crates/examples`.

## 3. Parity, gates and docs

- [x] 3.1 Write `sessiontrace` in both languages and add it to `make parity`. It agrees, and fails with a named case for each of: a read that stops a byte short, a rename that ignores a directory target, and a store that restores no registers after COUT.
- [x] 3.2 Change `scripts/gates_test.go` for the ported packages; then `scripts/gates.sh`. `go test ./scripts` passes.
- [x] 3.3 Update `AGENTS.md`, `README.md` and `docs/backlog.md`, and the deck slides `glance`, `arch` and `next`, and republish those. The live artifact shows them.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, `make bdd` and `make rust`; all pass.
