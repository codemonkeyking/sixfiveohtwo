# Proposal

## Why

Nothing in the shell puts lines in order or tells how two files differ.

## What Changes

- `sort [-nru] [file...]` and `diff [-q] old new`, in C, as programs of `/bin`.
- `fread` from `stdin` gives new lines for all returns, not only for the first byte of a block.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `bin-tools`: the two commands.
- `mini-c`: `fread` from standard input.

## Impact

- `examples/bin/sort.c`, `examples/bin/diff.c`, `examples/test/`, `examples/src/lib/stdio.asm` and the images of the C tools, `docs/os.md`, ADR 0186
