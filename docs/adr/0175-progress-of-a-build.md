# 175. Progress of a build

Date: 2026-12-27

## Status

Accepted

## Context

`cc` queues `cpp`, `mcc` and `asm` ([ADR 0100](0100-native-exec-build.md)). The shell shows each command as it starts, such as `mcc bin/.rails.i`, and then nothing for as long as the stage takes.

## Decision

- **The tools show it themselves**, since `cc` is gone when they run. `-p 2/3` gives a tool its place. It writes `2/3 mcc rails.c`, a dot for every 128 lines (1,024 for `asm`), and the lines or bytes at the end. The name is that of the C source, not of the hidden file.
- **It goes to `stderr`**, which passes a redirect, because the output of `cpp` goes to a file. No tool needs a file handle for it.
- **The commands are not shown.** The shell keeps silent about a queued line that starts with a space; such a line could be typed too, so nothing else changes. `make` goes on to show its commands.
- **Without `-p` a tool is silent**, so what `make`, the tests and a person get from `mcc hello.c` is as before. `cc -q` leaves `-p` out.
- Rejected: a clock. The three stages have no common memory for the start, and lines and bytes say more about the program.

## Consequences

- The cost is an increment for each line, far below 1% of a build.
- A path that is too long for the queue with `-p` is built without the log.
- To see the commands, read `examples/src/cc/stages.c`, or run the stages by hand.
