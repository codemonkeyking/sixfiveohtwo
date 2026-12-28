# Proposal

## Why

`mcc` loads a value again to test it right after a compare, takes 8 bytes for a small constant, and pushes the left side of an operator when the right side is a global.

## What Changes

- A test uses the flags of the compare before it, or looks at the variable itself. `== 0` and `!` turn the test round.
- A constant below 256 takes 3 or 5 bytes. One that goes into a global or local is stored from there.
- A global is an operand without a push, as a local is.
- A `switch` whose cases fit a byte compares one byte.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: the code for tests, constants, globals and `switch`.

## Impact

- `examples/src/mcc/`, `examples/src/lib/crt.asm`, the images in `examples/bin`, ADR 0173
