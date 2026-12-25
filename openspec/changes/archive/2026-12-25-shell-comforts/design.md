# Design

## Context

The shell has two parts (ADR 0144): 1,088 bytes free in the resident one, 925 in the second. Everything new runs before a line is executed, so all of it may be in either. The line is at `$0200`; `$0400` and `$0700` are free while it is typed.

## Goals / Non-Goals

**Goals:** the features of the proposal inside the free bytes, no ROM bytes, no new syscalls.

**Non-Goals:** quotes, script arguments, control flow, history on disk.

## Decisions

- **State lives in text bank 1**, which programs leave alone: history at `$0000`–`$03FF` (8 slots of 128 bytes, newest first, moved up by one memory-manager command), variables at `$1F00`–`$1FFF` as `NAME=value` strings, script depth at `$F502`, and four script records of 128 bytes at `$F600`–`$F7FF` (24-bit position, absolute path).
- **A script is read a line at a time**: open, seek, read 256 bytes, close. No handle stays open, because the shell closes them all before each prompt. The path is made absolute, so `cd` in a script does not lose it.
- **The queue comes before the script**, so a line that builds a program finishes first.
- **Expansion order:** variables, assignment, wildcards, redirects. Each works on the whole line, as wildcards do.
- **`>>` is a flag in the stage table's header** (`+3`) and bit 4 of the stage request. The host opens the file to append.
- **`$08` is Left, `$7F` Backspace.** The host already tells them apart. The cursor moves back with BS and forward by printing the character again, so wrapping and scrolling stay COUT's work.
- **Completion lists through `SYSCOLS`** as `ls` does. Names over 38 characters are cut there.

## Risks / Trade-offs

- [On a real terminal BS does not go up a row, so a line longer than the row looks wrong after moving back over its edge] → As Backspace already does; the window is right.
- [`sh file > out` redirects only `sh`, whose lines run after it] → Documented.
- [A line that builds a program passes the queue, so a `$` in a value is read again] → Accepted.
