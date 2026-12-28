# Proposal

## Why

A C program has no way to a fast inner loop, or to an interrupt.

## What Changes

- `#include "name.asm"` adds assembly to a program.
- `<irq.h>`: `irq_every` and `irq_stop`.
- The search for ways in `rails` is in assembly.
- A warning of `mcc` no longer stops a build on the host.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: assembly of a program, and interrupt handlers.
- `mini-c-preprocessor`: `#include "name.asm"` passes through.

## Impact

- `examples/bin/{cpp,mcc,rails}.c`, `examples/src/mcc/lex.c`, `irq.asm`, `irq.h`, `crates/cc`, the images, `docs/mini-c.md`, ADR 0177
