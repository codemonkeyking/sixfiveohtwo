# 128. The shell expands wildcards before it runs a line

Date: 2026-12-23

## Status

Accepted

## Context

A group of files could only be given by typing each name, and `/bin/sh` kept 8 words of a line and dropped the rest silently, as the C runtimes did ([ADR 0071](0071-cc65-c-programs.md), [ADR 0086](0086-mini-c-compiler.md)). The shell had 7 bytes left ([ADR 0127](0127-ls-in-columns.md)).

## Decision

- **`*` and `?` in the last part of a path** are replaced by the names that match, in name order. It happens to the text of the whole line, before it is split into stages, so built-ins, programs, pipelines and queued lines all get the names, and a new `>` file is not in its own list. In a line with a wildcard, words end up one space apart.
- **A list that does not fit runs nothing.** The line's 254 characters are the only limit; they hold at most 127 words. Over it the shell prints `too many arguments`, also when the line is too long for the queue that builds a program.
- **No match leaves the word as typed**, as `sh` does. Hidden names need a pattern that starts with a dot. Names with a space or a control character, and the names `<`, `>` and `|`, never match, since the shell would read them back as something else: `rm *` must not remove `a` because of a file `a b`.
- **Word offsets are at `$0300`**, over the stage table once a stage's files are open. **`argv` is at `$0700`**, 127 pointers and a null, for cc65 and mini-C. The image loader uses that page before the program runs, so the offsets cannot be there.
- **`ls` takes several paths**, files first and in columns.
- **The file that `>` writes cannot be opened for reading** (`EBUSY`, 16). `cat b a > a` grew without end when `b` was over 4 KB, and `cat * > all` would have done it often. The host compares files, not names, so links count too.
- **The shell's texts, its number printer and the matcher are in gaps of the ROM.** `SYSERRT` (`$D870`) gives the text of an error or message code, `SYSNUM8` (`$EF33`) prints a number in eight columns, and `SYSMATCH` (`$EA1C`) matches a name.
- Left out: quotes and a backslash, `[a-z]`, patterns in a directory part, and `mv` of several files.

## Consequences

- 615 bytes of ROM are used and only 102 are free, in pieces of at most 15. The shell has 31 bytes left. New ROM code has to make room first; `SYSERRT` is where the host's error texts could go.
- `TestFirmwareSectionsDoNotOverlap` compares the sections of each image, as one that runs into the next is overwritten without an error.
- `cat file > file` prints `File is the output` into the file, since the shell's errors go to standard output.
- A C program that writes to `$0700` loses its `argv`.
