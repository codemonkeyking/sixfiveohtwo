# Tasks

## 1. The second part of the shell

- [x] 1.1 Add tests in `crates/monitor/tests/shell.rs`: commands work after a program that fills `$C800`–`$CFFF` and returns, that crashes, and in a pipeline; and the two parts fit. Verify that they fail
- [x] 1.2 Move wildcards, `ls`, `rm`, `mv`, `mkdir` and `more` to `$C800` in `sh.asm`, stash them at the cold start and fetch them in `tidy`. Verify that the tests of 1.1 and the shell features pass
- [x] 1.3 Write ADR 0144 and update `docs/memory-map.md`, `docs/hardware.md` and `docs/os.md`. Verify that the ranges agree with `sh.asm`

## 2. The review

- [x] 2.1 Write `docs/review/memory.md` from measured sizes, and add its open suggestions to `docs/backlog.md`. Verify that each number has a command or a file behind it
- [x] 2.2 Update the slides `memmap`, `planes`, `os`, `glance` and `next` and publish them. Verify by reading the published files

## 3. Integration

- [x] 3.1 Run `make check` and `openspec validate`. Verify that both pass
