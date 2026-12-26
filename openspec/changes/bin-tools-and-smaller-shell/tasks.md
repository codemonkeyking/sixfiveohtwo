# Tasks

## 1. Ground for the programs

- [ ] 1.1 Note the cycles that `ls`, `cat a` and `ls | more` take today with `six -headless`, for the ADR; verify that the numbers are in the draft of ADR 0151
- [ ] 1.2 Add tests in `crates/osfs/tests/programs.rs` that native mode gives `Program::Image` for the eleven programs as `.asm` in `/bin` and still `Program::Build` for `echo.asm` and for `ls.asm` elsewhere; see them fail, extend the list in `crates/osfs/src/program.rs`, and verify that they pass
- [ ] 1.3 Add a test that a program which calls `$BB0C` gets an edited line and its length, see it fail, add the entry to `sh.asm` and its name to `include/os.asm`, and verify that it passes
- [ ] 1.4 Let `Root::with_shell` and `root_with` install the commands of `examples/bin` that moved and `examples/lib/bin/tool.asm`, so that they assemble in any root; verify with a test in `crates/testroot`

## 2. Commands that move

- [ ] 2.1 Add a test that `rm`, `mkdir`, `mv` and `clear` run from `/bin` (a root's own `rm.asm` wins) and that a failed one stops queued lines; see it fail, write `tool.asm` and the four programs, take them out of `sh.asm`, and verify that it and the existing tests of the four pass
- [ ] 2.2 Do the same for `cat`, with typed lines, Tab, redirected input and `File is the output`; verify that the existing tests pass unchanged
- [ ] 2.3 Add a test for `more a b`, see it fail, move `more` and let it go on to the next file; verify that it and the existing tests pass
- [ ] 2.4 Move `ls` with a test as in 2.1; verify columns, `-a`, `-l`, several paths and the fallback to a name a line with the existing tests, and that completion and wildcards still work
- [ ] 2.5 Add a test that a root with only `sh.asm` prints `ls: command not found` and that `mk`, Tab gives `mkdir `; verify that `the_shell_of_bin_fits` passes and note the sizes it prints
- [ ] 2.6 Update `docs/os.md`: which commands are programs, which files a root needs, the entry `$BB0C`, `mon` after a command, and the images of the app; verify the examples in it against a session

## 3. New programs

- [ ] 3.1 Add scenarios of `specs/bin-tools` for `cp` to `features/os-shell.feature` and unit tests for a file of 0, 256 and 257 bytes, a path that is too long and a destination that is a directory's name; see them fail, write `cp.asm`, and verify that they pass
- [ ] 3.2 Do the same for `head`, with counts of 0 and 65535, a bad count, and a file without a last LF; verify that they pass
- [ ] 3.3 Do the same for `wc`, with an empty file, a word across two blocks and a count over 65535; verify that they pass
- [ ] 3.4 Do the same for `grep`, with a match across two blocks, a line over 4,096 bytes, each option, and the three exit statuses; verify that they pass
- [ ] 3.5 Add the native mode scenarios `ls | grep notes` and `cat a > b` to `features/native-build.feature`; verify that they pass and no `run` line is shown
- [ ] 3.6 Add the four to the table of commands in `docs/os.md`; verify its examples against a session

## 4. The app and the records

- [ ] 4.1 Add a test in `crates/bundle/tests` that the eleven programs are in the app as images and `ls | wc -l` works in its root, see it fail, add them to `BOOT`, and verify that it passes
- [ ] 4.2 Write ADR 0151 (what moved, what stays and why, the host's list, `$BB0C`, the include with code, cycles before and after, bytes free) and add it to `docs/adr/README.md` and `AGENTS.md`; verify that the links resolve
- [ ] 4.3 Update `docs/backlog.md`: items 5, 8 and 11 say how much room the shell has now; correct the Purpose in `openspec/specs/os-shell/spec.md`, which calls `ls` and `cat` built in; verify that no text still names a moved command as a built-in with `grep -rn "built-in" docs rom examples`
- [ ] 4.4 Update the slides `os`, `glance` (ADR count, lines of 6502) and `next`, and republish those files; verify the live version

## 5. Integration

- [ ] 5.1 Run `make check` and `openspec validate bin-tools-and-smaller-shell --strict`; both pass
- [ ] 5.2 In a window with `make run`, use `ls`, `ls | more`, `cat > n.txt` with the arrow keys, `cp`, `grep` and `clear`; verify that each starts without a noticeable wait
