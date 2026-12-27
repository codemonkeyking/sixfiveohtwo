# Proposal

## Why

In `a ? b : c` mcc gives the result the type of `c` and leaves `b` as it is, so a program can get a wrong value: with `char v = 1`, `v ? 65536L : v` is 0. A pointer in `b` beside a 0 in `c` becomes an `int`.

## What Changes

- Both arms are converted to their common type, as C89 has it, and the result has that type.
- A pointer beside an integer constant 0 gives the pointer's type, in either order.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: the type and value of the conditional expression.

## Impact

- `cond` in `examples/src/mcc/parse.c`, the image of `mcc`, `features/mini-c.feature`
