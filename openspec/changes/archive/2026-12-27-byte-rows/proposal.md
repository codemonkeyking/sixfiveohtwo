# Proposal

## Why

`mcc` writes each byte of a table or string on a line of its own: 7,366 of the 12,932 lines of `lunar`. `asm` reads line by line, twice, and takes half of the time of a build.

## What Changes

- `mcc` writes up to 32 bytes on a `.byte` line.
- `asm` reads a value such as `$1F` in such a list without its general way for expressions.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: how tables and strings are written.

## Impact

- `examples/src/mcc/`, `examples/src/asm/enc.c`, `examples/bin/mcc.c`, the images in `examples/bin`
