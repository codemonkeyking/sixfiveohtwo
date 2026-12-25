# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 4 only.

## 1. Gates

- [x] 1.1 Write `crates/testroot/tests/gates.rs` with the table of the design, and see it fail; then change `scripts/gates.sh`. It passes.
- [x] 1.2 Write `crates/testroot/tests/each_test.rs`, ported from Go. It passes, and fails when `each-test.sh` hides a failure.
- [x] 1.3 Change the `Makefile` (`test`, `lint`, `fmt`, `bdd`, `check`, `functional`, `c-testsuite`, the examples), the workflow, `mise.toml` and `.gitignore`. `make help` lists the targets.

## 2. Removal

- [x] 2.1 Move the test data to `crates/{cc,cpu,sound}/testdata`, and change the tests and features that read it. They pass.
- [x] 2.2 Remove Go, the traces and the crate `trace`. `git ls-files '*.go'` prints nothing, and the workspace builds without warnings.

## 3. Docs

- [x] 3.1 Change the startup screen's test, then `examples/bin/splash.asm`. The test passes.
- [x] 3.2 Write ADR 0142, change the status of the ADRs it supersedes, and list it in `docs/adr/README.md` and `AGENTS.md`. The links resolve.
- [x] 3.3 Update `README.md`, `AGENTS.md`, `NOTICE`, `docs/`, the comments that name Go or its files, and `docs/backlog.md`. A search for Go's names finds only ADRs, reviews and archived changes.
- [x] 3.4 Update the deck slides `cover`, `glance`, `arch`, `moninside`, `mmregs`, `os` and `next`, and republish them. The live artifact shows them.

## 4. Integration

- [x] 4.1 `make check`, `make functional` and `make c-testsuite` pass with no Go in the path, `make hello` opens the window, and `go65 -headless -root examples` runs a shell session.
