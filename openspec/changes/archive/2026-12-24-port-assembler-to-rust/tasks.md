# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 5 only.

## 1. Shared parts

- [x] 1.1 Test in Go that a macro called with too few arguments is an error that names it and both counts, and leaves memory alone; then fix `internal/assemble`. `go test ./internal/assemble` passes.
- [x] 1.2 Move generator, digest and block printing out of the two `cputrace` programs into `internal/parity/trace` and `crates/trace`, tests with them. `make parity` still agrees on 815 blocks.

## 2. Crates

- [x] 2.1 Port the tests of `video` and `text`, font included; then the crates. Their tests pass, and `NOTICE` still credits the font.
- [x] 2.2 Port the tests of `clock`, with one for cycles that go back; then the crate. Its tests pass.
- [x] 2.3 Port the tests of `assemble` (addressing modes, macros, includes, roots, literals, overlays, names, optab); then the crate. Its tests pass.
- [x] 2.4 Port the tests of `load`, with one for the text of a file error; then the crate. Every example assembles, and its tests pass.
- [x] 2.5 Port the tests of `display` (formats, blending, snapshots, device); then the crate. Its tests pass.
- [x] 2.6 Write ADR 0135 (patterns by hand, bytes, file errors, device told of stores) and list it in `docs/adr/README.md` and `AGENTS.md`. The links resolve.

## 3. Parity

- [x] 3.1 Write `hosttrace` in both languages with the five kinds of blocks of design decision 7. Run by hand, both print the same.
- [x] 3.2 Let `make parity` run both pairs at once. It agrees, and fails with a named case for each of: a wrong opcode in one addressing mode, a changed error text, and a blend that rounds down.

## 4. Gates and docs

- [x] 4.1 Change `scripts/gates_test.go` for 6502 sources, the ported packages and the window; then `scripts/gates.sh`. `go test ./scripts` passes.
- [x] 4.2 Update `AGENTS.md`, `README.md` and `docs/backlog.md`, and the deck slides `glance`, `arch` and `next`, and republish those. The live artifact shows them.

## 5. Integration

- [x] 5.1 Run `make test`, `make lint`, `make bdd` and `make rust`; all pass, and `make rust` takes under a minute with a warm build.
