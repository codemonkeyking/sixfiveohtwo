# Tasks

Each task that changes behavior starts with its test, seen to fail for the expected reason. Tests go in `crates/monitor/tests/shell.rs` unless another file is named.

## 1. The exit status

- [x] 1.1 Add tests for `$?` after a program, a failing and a working built-in, an assignment, an empty line, a refused line, 126, 127 and a pipeline; add `STATUS` and the number routine to `sh.asm`, and verify that they pass
- [x] 1.2 Add tests that `sh` without a file, `mon nope`, and a script that disappears or has a line that is too long give 1; set the status there and verify that they pass
- [x] 1.3 Add tests for 130 after Ctrl+C, 132 after a crash, and a queue that does not go on after either (this one checks the suspected bug); store the status in `stop_program`, call `qexit` in `abort`, and verify that they pass
- [x] 1.4 Add tests for `$?` after `sh go`, after an empty script, after `exit` in a script and after queued lines; verify that they pass
- [x] 1.5 Describe `$?` and the table of statuses in `docs/os.md`; verify its examples against a session

## 2. The arguments of a script

- [x] 2.1 Change the test lines that expect `$1` to stay and `sh a b` to fail, and add tests for `$0` to `$9`, `$10`, `$#`, `$*`, `$@`, several spaces between arguments, wildcards, a line full of arguments, and the values at the prompt; store the words in `b_sh`, replace them in `vexp`, and verify that they pass
- [x] 2.2 Add a test of four scripts deep, each with its own arguments and with them again after the inner one ends; verify that it passes
- [x] 2.3 Describe the arguments in `docs/os.md` and the README's table; verify the examples against a session
- [x] 2.4 Add `$EB00`–`$EFFF` to `docs/memory-map.md`, `docs/hardware.md` (with the note on the status of a stopped program) and `docs/review/memory.md`; verify with `grep` that no program in `examples/` uses the range and no text calls it free

## 3. `$_` and `$!`

- [x] 3.1 Add tests for `$_` after a word, a wildcard, a redirect, a pipeline, a command alone, an assignment, an empty line and queued lines, before the first command, and for `$_x9`; store the word where a command starts, and verify that they pass
- [x] 3.2 Add tests that `$!` is empty and that `$$`, `$.` and a `$` at the end stay; verify that they pass
- [x] 3.3 Describe both in `docs/os.md`; verify the examples against a session

## 4. Scenarios and records

- [x] 4.1 Add scenarios to `features/os-shell.feature` for `$?`, `sh go a b` and `$_`; verify that `make bdd` passes
- [x] 4.2 Write ADR 0152 (where the status and the words are kept, the status of each case, where it differs from `sh`, bytes free after) and add it to `docs/adr/README.md` and `AGENTS.md`; verify that the links resolve
- [x] 4.3 Update items 5, 8 and 13 of `docs/backlog.md` where they name the shell's free bytes or `$?`; verify the numbers with the output of `the_shell_of_bin_fits`
- [x] 4.4 Update the slides `os`, `glance` (ADR count, lines of 6502) and `next`, and `memmap` and `hwmap` if they list the ranges of bank 1, and republish those files; verify the live version

## 5. Integration

- [x] 5.1 Run `make check` and `openspec validate shell-special-parameters --strict`; both pass
- [ ] 5.2 With `make run`, run a script with arguments that uses `$?`, and `cat` a file and then `vi $_`; verify both in the window
