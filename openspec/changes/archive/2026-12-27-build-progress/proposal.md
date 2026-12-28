# Proposal

## Why

The shell shows the command of each stage of a build, with the names of hidden files, and then nothing until the stage ends. A large program looks as if it hangs.

## What Changes

- Each stage shows its place, its name and the source, a dot for every so many lines, and what it made: `2/3 mcc rails.c ....... 2083 lines`.
- `cc -q` shows only errors.
- The shell does not show a queued line that starts with a space.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `cc-driver`: the log, and `-q`.
- `os-shell`: queued lines that are not shown.

## Impact

- `examples/src/cc/`, `examples/bin/{cc,cpp,mcc,asm}.c`, `sh.asm`, the images in `examples/bin`, ADR 0175
