# Proposal

## Why

The random tests of `mcc` hold expressions only. A generator of whole programs found nothing wrong during the last review, but it was thrown away, and the next changes to `mcc` are about the code that it writes for tests, loops, constants and globals.

## What Changes

- A test makes programs with functions, loops, `switch`, arrays, structs and pointers from a fixed seed, works out what each prints, and compares.
- They are compiled in main memory, in segments and paged in turn.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: whole random programs beside the expressions.

## Impact

- `crates/examples/tests/`
