# Proposal

## Why

With a native build, the lines that build a program go to the end of the shell's queue. So of a queued `a.c ; b`, `b` runs first, and so do later queued lines. A command that has to be built itself sees the `$?` of its build.

## What Changes

- A build has a queue of its own. What is left of the line and of the queue waits until the command has run.
- A build that fails is a command that fails: `;` and `||` go on after it, also in a queued line.
- The command sees the `$?` from before its build.
- A command that has to be built can be as long as any other, not 79 characters.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `native-run`: the order, the status and the length.
- `os-shell`: the limit of 79 characters goes.

## Impact

- `examples/bin/sh.asm`, `examples/bin/run.c` and its image, `docs/os.md`, ADR 0189
