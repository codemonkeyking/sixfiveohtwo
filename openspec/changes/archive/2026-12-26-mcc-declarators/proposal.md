# Proposal

## Why

`mcc` refuses declarations that ordinary C89 programs have, function pointers above all: 24 of the 50 tests on the skip list. Both need the same new reader of declarators, so one change has both. The two new examples will want tables of functions.

## What Changes

- Declarators nest: pointers to arrays, pointers to functions, functions that return them, arrays of them.
- A function's name is a value, `&f` and `*p` work, and `p(...)` calls through a pointer, with conversion of the arguments when the type has a prototype, also between overlay segments.
- String literals side by side join. A tentative definition may be repeated. An `extern` that nothing uses needs no definition. Functions and variables share a declaration. A label may have the name of a typedef.
- Tags, typedefs and enum constants end with their block. Their room in the tables is free again.
- Inner braces of an initializer may be left out. A function may be declared inside another one.

Not in this change: names of more than 15 characters. The two tests that have them also need GNU extensions.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: declarators, function pointers, scopes, initializers, string literals.

## Impact

- `examples/src/mcc/*.c`, the images of the tools, `features/mini-c.feature`, `features/c-testsuite.skip`, `docs/mini-c.md`, ADR 0162
