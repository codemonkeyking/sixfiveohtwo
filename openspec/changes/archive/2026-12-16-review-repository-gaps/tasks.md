## 1. Read and measure

- [x] 1.1 Per-package coverage: run `go test -coverprofile` for each gated package and list uncovered lines and branches in `internal/cpu` and its family packages.
- [x] 1.2 Review `internal/cpu` families (registers, flags, branches, math, control) for opcodes or flags lacking edge-case tests, and for wrap errors.
- [x] 1.3 Review `internal/computer`, `internal/load`, `internal/video`, `internal/display`, `internal/text`, `internal/tty` for bank-boundary, address-wrap, and unchecked-error problems.
- [x] 1.4 Review `internal/assemble`, `internal/cc`, `internal/osfs`, `internal/clock`, `internal/keyboard`, `internal/monitor`, and `cmd/go65`.
- [x] 1.5 Review `rom/kernal.asm`, `monitor.asm`, `monext.asm`, `shell.asm` and `rom/firmware_test.go`: paths with no test (monitor, shell, vi, standard-I/O port).
- [x] 1.6 Review `examples/`, `features/`, and the test files for weak or missing assertions.
- [x] 1.7 Compare each spec in `openspec/specs/` and each ADR against the code; note mismatches.

## 2. Report and tests

- [x] 2.1 Write `docs/review/repository-review.md` with the coverage list, a ranked findings list (id, file:line, kind, evidence, fix), and a line for each gap class with no findings.
- [x] 2.2 Add a skipped reproduction test for each finding a Go test can show, naming the finding id.
- [x] 2.3 Add one line to deck `next` about the review.

## 3. Checks

- [x] 3.1 Run `make test`, `make lint`, and `make bdd`.
- [x] 3.2 Remove item 6 from `docs/backlog.md`.
