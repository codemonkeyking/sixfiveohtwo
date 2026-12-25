# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 4 only.

## 1. Features

- [x] 1.1 Write tests of the reader (background, outline, doc string, escapes in a table, a line it does not know) and of the step patterns; then both. They pass.
- [x] 1.2 Write the test that runs `features/`; then the world and its steps. All 365 scenarios pass.
- [x] 1.3 Check that the scenarios can fail: a wrong register, a wrong screen row, and a wrong note each fail with file, line and step.

## 2. c-testsuite

- [x] 2.1 Port the tests of the skip list, the output and the tags; then the run. It gives 124 passed, 50 skipped, 0 failed, as in Go.

## 3. Parity, gates and docs

- [x] 3.1 Write both `featuretrace` programs and add them to `make parity`. They agree, and differ in a named file when an escape, a background or an example row is read wrongly.
- [x] 3.2 Change `scripts/gates_test.go` for `features/`; then `scripts/gates.sh`, the `Makefile` and the `rust` job. `go test ./scripts` passes.
- [x] 3.3 Write ADR 0141 and list it in `docs/adr/README.md` and `AGENTS.md`. The links resolve.
- [x] 3.4 Update `AGENTS.md`, `README.md` and `docs/backlog.md`, and the deck slides `glance`, `arch` and `next`, and republish those. The live artifact shows them.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, `make bdd`, `make rust` and `make rust-c-testsuite`; all pass.
