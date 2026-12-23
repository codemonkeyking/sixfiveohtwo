# Design

## Context

The shell splits a line at `<`, `>` and `|` (`sys_line`), opens a stage's files, then cuts the stage's command into words (`tokenize`). It keeps 8 word offsets in zero page. A program gets the text after its name at `ARGPTR`, in a copy of the line at `$0600`; the C runtimes split that again, into tables of 9 pointers.

Measured: the shell has 7 bytes free. ROM has 717, in pieces: 144 at `$D870`, 109 at `$EF33`, 87 at `$EA1C`, 70 at `$FEBA`, 66 at `$DF8E`, 56 at `$EFC8`, and smaller ones.

## Goals / Non-Goals

**Goals:** patterns that work the same for every command, and no command that runs on half a list.

**Non-Goals:**
- Quotes or a backslash. A real `*` can be typed when nothing matches it, and a file named `*` matches itself.
- Patterns in a directory part (`*/a.c`), `[a-z]`, and `{a,b}`.
- `mv` of several files, `mkdir` of several names. `mv *.c dir` prints `too many operands` and moves nothing.
- Lines over 254 characters.

## Decisions

**Expand the text of the line, before it is split into stages.** One step then serves built-ins, programs and queued lines, and a list that does not fit stops the line before a file is opened or cut to nothing. It also keeps a new `>` file out of its own list. Rejected: expanding each stage as it starts, which has neither property; and built-ins that walk the matches, which programs could not use.

**Work in `$0700`, then copy back to the line at `$0200`.** Names arrive in `IOBUF` from `SYSRDIR`, already in name order, so nothing is sorted or kept. Rejected: the slots of ADR 0127 in bank 1, since the line's 254 characters are the limit anyway.

**The length of the line is the only limit.** Word offsets move from zero page to `$0300`, whose stage table is not needed again once a stage's files are open. The image loader uses `$0700` while it loads a program, so the offsets cannot live there. `argv` can: both runtimes run after the loader, and put up to 127 pointers and the null in that page, with no room taken from programs. A program that wants the page, as `vi` does, does not use `argv`.

**No match means as typed**, as in `sh`. `cat`, `ls` and `rm` then name the pattern in their own message. Rejected: an error of the shell's own, which costs bytes and stops commands such as `echo what?`.

**Names with a space are left out.** They would be split again: `rm *` with a file `a b` would remove `a` and `b`. The shell cannot name such files today either.

**`ls` gathers file names in the slots of ADR 0127** as it does for a directory, and falls back to a name a line in the same cases. Directories come in a second pass over the words.

**The host refuses to open the `>` file for reading.** `internal/osfs` knows the file and can compare with `os.SameFile`, so a link or another path to it is caught too. It returns a new code, 16 (`EBUSY`). Rejected: stopping `cat` at the size a file had when it was opened, which costs shell bytes and helps only `cat`.

**Room: texts and leaf routines go to ROM.** `SYSERRT` gives the text of a code, for all 20 texts of the shell; `SYSNUM8` prints a number; `SYSMATCH` is the matcher. The first estimate of 400 bytes for the new code was too low: it took 580. So the matcher went to ROM too, and the shell shares its sequences for opening a file and printing a path. That uses 615 bytes of ROM, in gaps, and leaves 102. `getline` (122 bytes) had no gap that holds it whole.

**ADR 0128** records the order, the limits, the use of `$0300` and `$0700`, and what is left out.

## Risks / Trade-offs

- [`rm *` has no undo] → It is what was typed. Hidden names, names with a space and directories stay.
- [A program built in the machine takes at most 79 characters, with `run` and its path] → `too many arguments` instead of silence. A program that is built already takes the whole line.
- [102 bytes of ROM are left] → Backlog items that need ROM have to make room first. Item 4, error texts in ROM, can use `SYSERRT`.
