# Tasks

## 1. Tests first

- [x] 1.1 In `crates/go65/tests/` and the tests in `crates/go65/src/session.rs`, expect `Usage: six`, the `SIX_*` variables and the cache directories ending in `six`; run `cargo test -p go65` and see them fail on the old name
- [x] 1.2 In `crates/cc/tests/cc.rs`, expect the target directory `six` with `six.lib`, `six.cfg` and `include/six.h`; run `cargo test -p go65-cc` and see it fail on the missing target

## 2. The rename

- [x] 2.1 `git mv` `crates/go65` to `crates/six`, `lib/go65` to `lib/six` (with `six.cfg`), and the `go65*` files in `include/` and `examples/lib/mcc/`; verify `git ls-files | grep -i go65` lists only ADR 0044 and archived changes
- [x] 2.2 Replace `go65` with `six` and `GO65` with `SIX` in the tracked files that design.md covers; verify `git grep -il go65 -- . ':!docs' ':!openspec'` prints nothing
- [x] 2.3 Sort the dependency lists, run `cargo fmt` and update `Cargo.lock`; verify `cargo build --release --locked` makes `target/release/six`
- [x] 2.4 Delete `tools/cc65/go65` and run `make clib`; verify `tools/cc65/six` has `six.lib`, `six.cfg`, `include/six.h` and `include/sixsys.h`, and that the tests of 1.1 and 1.2 pass
- [x] 2.5 Read the changed comments and messages, and write `six` as code where it reads as a number; verify with `git diff -M`

## 3. Documentation

- [x] 3.1 Write `docs/adr/0143-name-the-runner-six.md` with the old and new names, and add it to `docs/adr/README.md` and the list in AGENTS.md; verify that both links resolve
- [x] 3.2 Read README.md, AGENTS.md, NOTICE, `docs/*.md` and `docs/review/copyright-audit.md` after the substitution, and add the variables and the cache directory to README as a short migration note; verify that the README's headless `hello-world.asm` command runs as `six`, and that `git grep -il go65 -- docs README.md AGENTS.md NOTICE` lists only history, the migration note and ADR 0143
- [x] 3.3 In `openspec/specs/`, change the name in the Purpose of `host`, `headless-run` and `c-runtime`, and in the scenario titles "Tic-tac-toe via go65" (`project-readme`) and "go65 names the window from the first file" (`text-window`), with the same titles in this change's deltas; verify `openspec validate rename-runner-to-six --strict` passes
- [x] 3.4 Update the slides `arch`, `monitor` and `os`, the ADR count on `glance`, and `next`; republish those files to the artifact and verify that it shows them

## 4. Integration

- [x] 4.1 Run `make check`, `make functional` and `make c-testsuite`; verify that all pass
- [x] 4.2 Run `echo ls | six -headless -root examples` and `examples/hello.c` from the shell; verify that both work with no `GO65_*` variable set

## Workflow follow-up

- After archiving, verify that `git grep -il go65 -- openspec/specs` prints nothing.
