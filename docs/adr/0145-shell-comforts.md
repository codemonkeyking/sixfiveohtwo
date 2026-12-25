# 145. Completion, history, variables, scripts and `>>` in the shell

Date: 2026-12-25

## Status

Accepted

## Context

A review of the shell against a small Unix shell found what its user misses most, in this order: completing names, appending to a file, variables, scripts, and bringing back and mending earlier lines. [ADR 0144](0144-second-part-of-the-shell.md) made about 2,000 bytes of room.

## Decision

- **State is in text bank 1.** History has 8 slots of 128 bytes at `$0000`–`$03FF`, newest first; a new line moves the others up with one memory-manager command. Variables are `NAME=value` strings at `$1F00`–`$1FFF`. The number of running scripts is at `$F502`, and `$F600`–`$F7FF` has a record of 128 bytes for each of up to four: the position of the next line and the path from the root.
- **Tab completes at the prompt** and inserts spaces in text typed to a command, as before. The first word of a command matches built-ins and the programs of `/bin`, by the name that runs them; other words match files. The choices are printed only when Tab adds nothing, through `SYSCOLS`, which cuts names at 38 characters.
- **A line is expanded as text, in this order:** variables, an assignment, wildcards, operators. As there are no quotes, a value is one word.
- **A script is read a line at a time**, with open, seek, read and close for each, because the shell closes every handle before a prompt. It goes on after an error, as `sh` does. Queued lines run before its next one, so a line that builds a program is done first. A stopped program ends all scripts.
- **`>>` is bit 4 of the stage request** (27); the host opens the file at its end.
- **Left is `$08` and Backspace `$7F`**, as the host has always sent them; the shell took both for Backspace. Home and End are new key bytes, `$01` and `$05`, from the window (also Ctrl+A and Ctrl+E) and a terminal.
- Left out: quotes, `$1` and `$?`, `&&` and `if`, history on disk, and redirecting a whole script.

## Consequences

- The shell uses 5,062 of its 5,376 bytes. The next feature has to be a program in `/bin` or make room.
- `sh file > out` redirects `sh`, which prints nothing itself, and not the lines it runs.
- A line that builds its program goes through the queue and is expanded twice, so a `$NAME` in a value would be replaced then.
- A program that writes these ranges of bank 1 changes the history, the variables or a script. None in `examples/` does.
- The queue's head and count were stored at `$F502`, not at `$F500` as [ADR 0106](0106-shell-queue-in-bank-1.md) says. They are at `$F500` now.
