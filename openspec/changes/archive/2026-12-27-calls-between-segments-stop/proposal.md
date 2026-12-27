# Proposal

## Why

The calls between the segments of a program wait in one page, 3 bytes for each. Past 85 of them the place wraps, and the program returns to the wrong address without a message.

## What Changes

- The 86th call ends the program with status 1 and `mcc: too many calls between segments`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: calls between overlay segments.

## Impact

- `examples/src/lib/crt.asm`, `examples/src/lib/ovfile.asm`, `docs/mini-c.md`
