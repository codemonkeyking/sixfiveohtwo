# 154. The host reports errors by number

Date: 2026-12-26

## Status

Accepted. Changes ADR 0101 and ADR 0108.

## Context

The host wrote texts such as `No such file or directory` for a command, a path or a redirect that failed. The shell has the same texts for its commands since [ADR 0153](0153-shell-routines-out-of-the-rom.md). The backlog asked to move the host's table into the ROM.

## Decision

- **The shell's table, `SHERRT`, is the only one.** The host gives the number. Rejected: a table in the ROM, which would partly reverse ADR 0153 and take about 220 of the bytes that new ports need.
- **`IOBUF` has text only when a number cannot explain the error**, such as `unknown mnemonic: LDQ` or `writes firmware at $F000`. It is empty after any other failed `SYSEXEC` or `SYSLOAD`. After a refused redirect it holds the path, as only the host knows which one failed.
- **`command not found` depends on the name:** error 2 for a name without a slash. An empty text used to mean it.
- **The code is in the second part of the shell.** A redirect of a later stage can fail after a program has overwritten that part, so the shell fetches it first.

## Consequences

- When `/bin/sh` is missing, the monitor starts with `no /bin/sh` and no reason.
- A program that calls `SYSEXEC` or `SYSLOAD` gets the text from `SHERRT`.
- A root with an older `sh` shows such errors without their text, or as `command not found`.
- The shell uses 5,202 bytes: 75 are free in the part that stays and 99 in the other.
