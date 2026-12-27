# Tasks

## 1. Numbers instead of texts

- [x] 1.1 Change the tests of `crates/osfs/tests/programs.rs` and `crates/monitor/tests/session.rs` to expect no text with a number, and add one of a missing `/bin/sh` in a mounted root, and of a redirect to a directory in a later stage of a pipeline after a program that fills `$C800`–`$CFFF`; verify that the first ones fail
- [x] 1.2 Remove `Errno::message` and `redirect_text`; let a refused redirect leave its path; verify that 1.1 passes and that the shell's tests fail for want of the texts
- [x] 1.3 Print the texts in `sh.asm`, with the code in its second part; verify that `crates/monitor/tests/{shell,tools,session}.rs` pass unchanged but for 1.1

## 2. Documents and integration

- [x] 2.1 Write ADR 0154; update both indexes, `docs/os.md`, `include/os.asm`, `docs/backlog.md` and the slides
- [x] 2.2 Run `make check` and `openspec validate`; verify that both pass
