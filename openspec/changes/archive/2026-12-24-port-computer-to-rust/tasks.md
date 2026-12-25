# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 4 only.

## 1. Crates

- [x] 1.1 Add `crates/rom` with the ROM tests that need no file system (origins, overlaps, sections, shared entries, gaps). They pass; the two about `/bin/sh` come with step 5.
- [x] 1.2 Port the tests of banks, switches, protection and the new machine; then `Devices`, `Bus` and `Computer`. They pass.
- [x] 1.3 Port the tests of memory manager, timer, IRQ, clock and standard I/O; then those devices. They pass. `cargo tree` shows `jiff` alone as a new package.
- [x] 1.4 Port the tests of the sound registers, sample channel and file port; then those devices. They pass.
- [x] 1.5 Port the tests of hosted runs and keys, and `keyboard` with its tests. They pass.
- [x] 1.6 Write ADR 0137 (devices, picture counter, jiff, keyboard threads) and list it in `docs/adr/README.md` and `AGENTS.md`. The links resolve.

## 2. The ROM's tests

- [x] 2.1 Port the tests of text output, wrapping, printing, `HCHAR` and arithmetic, with both pinned hashes. They pass.
- [x] 2.2 Port the tests of lines, shapes, sprites and turning, with their references and examples. They pass.
- [x] 2.3 Port the orbits model, its tests, and the fit as an ignored test. They pass, and the fit prints the same table as in Go.

## 3. Parity, gates and docs

- [x] 3.1 Write `machinetrace` in both languages and add it to `make parity`. It agrees, and fails with a named case for each of: a timer that ticks a cycle late, a memory-manager move that forgets overlap, and a picture change that is not counted.
- [x] 3.2 Change `scripts/gates_test.go` for `internal/computer` and `internal/keyboard`; then `scripts/gates.sh`. `go test ./scripts` passes.
- [x] 3.3 Update `AGENTS.md`, `README.md` and `docs/backlog.md`, and the deck slides `glance`, `arch` and `next`, and republish those. The live artifact shows them.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, `make bdd` and `make rust`; all pass, and `make rust` takes under a minute with a warm build.
