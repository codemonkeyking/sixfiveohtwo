# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 6 only.

## 1. Room in the shell

- [x] 1.1 Move `num8` with its table, the error texts with their lookup, and the parser's messages from `examples/bin/sh.asm` to the ROM gaps in the design, with names in `include/os.asm`. `go test ./internal/monitor ./rom` passes with only the ROM minimum changed, and `TestShellFits` logs at least 400 free bytes.

## 2. More words

- [x] 2.1 Test `rm` with ten files and a line of 127 words, then move the word offsets to `$0300` and lift the limit of 8. Tests pass, also for a program that loads from an image, whose loader uses `$0700`.
- [x] 2.2 Test `argc`, the last argument and the null pointer with 10 and with 126 arguments, for `cecho` built with cc65 and with `mcc`; then put `argv` at `$0700` in `lib/go65/args.c` and `examples/lib/mcc/crt.asm`. Tests in `internal/cc` and `internal/monitor` pass.
- [x] 2.3 Test that a source program whose line does not fit the queue prints `too many arguments`; then add the message. The test passes.

## 3. Wildcards

- [x] 3.1 Table-test the matcher through `echo`: `*`, `*.asm`, `a*`, `a*b*c`, `**`, `?`, `a?`, `*?`, a pattern longer than the name, a name that repeats the part after `*`, and no match. Then add the matcher and the expansion for the current directory. Tests pass.
- [x] 3.2 Test `src/*.c`, `/bin/*`, `*/a` (as typed), a missing directory, hidden names, names with a space, and files named `<`, `>` and `|`; then add them. Tests pass.
- [x] 3.3 Test an expansion to exactly 254 characters, one more, and 127 and 128 words, each with `rm` and as the second stage of a pipeline: over the limit nothing is removed, no output file is made, and the queue is dropped. Then add the checks. Tests pass.
- [x] 3.4 Test `ls > *.txt` and `cat < ?`; then add `misplaced wildcard`. Tests pass, and no file is created.

## 4. ls and the output file

- [x] 4.1 Test `ls` with several files, files and directories, a missing one among them, `-l`, output to a file, and a name over 38 characters; then loop over the paths. Tests pass, and the tests of ADR 0127 are unchanged.
- [x] 4.2 In `internal/osfs`, test that opening the redirect's file for reading fails, by its own path and through a link, and works again after the stage; in `internal/monitor`, test that `cat b a > a` with 10,000 bytes in `b` ends. Then add the check, `EBUSY` and its text. Tests pass.

## 5. Records

- [x] 5.1 Add Godog scenarios to `features/os-shell.feature` for `*.asm`, a directory, no match, too many arguments, `ls *.asm`, and `cat` into its own input. They pass.
- [x] 5.2 Write `docs/adr/0128-shell-wildcards.md`, with its lines in `docs/adr/README.md` and `AGENTS.md`. Both links resolve.
- [x] 5.3 Update `docs/os.md` (wildcards, limits, `ls`, `EBUSY`), `docs/c.md`, `docs/mini-c.md`, `docs/memory-map.md` (`$0300`, `$0700`, ROM), `docs/hardware.md` where it names them, and `README.md`. The examples in them match a run with `go65 -headless`.
- [x] 5.4 Update the slides `os`, `syscalls`, `memmap`, `glance` and `next` where they describe this, render them, and republish only those files.

## 6. Integration

- [x] 6.1 Run `make test`, `make lint` and `make bdd`. All pass.
- [x] 6.2 In a copy of `examples`, run `ls *.asm`, `cat bin/*.asm | more` and `rm bin/*.c` with `go65 -headless`. Each does what it says, and the last leaves the other files.
