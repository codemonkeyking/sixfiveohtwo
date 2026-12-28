# Proposal

## Why

Programs are written around limits of `mcc`: 250 bytes of variables in a function, names of 15 characters, no structs by value, no `extern` in a function. And three common mistakes show only when the program runs.

## What Changes

- Arrays and structs of over 64 bytes may take 1,024 bytes in a function.
- Names have up to 31 characters, as C89 asks for. `asm` takes 39.
- Structs of up to 240 bytes are parameters and results.
- `extern` in a function.
- Warnings: no `return` at the end, an unused variable, and a constant that an assignment cuts.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: these limits, and the warnings.

## Impact

- `examples/src/mcc/`, `examples/src/asm/sym.c`, `examples/src/lib/`, `docs/mini-c.md`, the images in `examples/bin`, ADR 0174
