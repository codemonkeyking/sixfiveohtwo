# Proposal

## Why

`unsigned char c = 300;` and `{262, 1}` are cut to a byte without a message, so a program gets a wrong value. `int *p = &a[2];` and `a + 2` are refused for globals, though the assembler knows both.

## What Changes

- `mcc` prints a warning for an initializer that is cut, and compiles it as before.
- The initializer of a global pointer may be a place in a global: elements, members, and a number added or taken away.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: initializers.

## Impact

- `examples/src/mcc/parse.c`, `examples/bin/mcc.c`, `docs/mini-c.md`
