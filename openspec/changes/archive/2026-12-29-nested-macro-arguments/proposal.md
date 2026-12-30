# Proposal

## Why

`cpp` loses text when a macro with arguments is used in the argument of another: `S(b + S(1))` becomes `(()((1))`. Mostly there is no error, so a program or a test silently says something else. It was found with the tests of `quarry`.

## What Changes

- What stands before a macro call in an argument, or in an `#if` or `#line`, is kept.
- `examples/bin/cpp` is built again.
- `examples/test/quarry_test.c` no longer works around the bug.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c-preprocessor`: a requirement that arguments and `#if` lines keep the text around the macros in them.

## Impact

- `examples/bin/cpp.c`, the image `examples/bin/cpp`, `features/mini-c-preprocessor.feature`, `examples/test/quarry_test.c`
- No program of `examples/` changes: with the fix in a copy, the output of `cpp` for 21 C programs of `examples/bin` was the same as before
- No ADR: this is a fix of what [ADR 0093](../../../docs/adr/0093-mini-c-preprocessor.md) already decided
