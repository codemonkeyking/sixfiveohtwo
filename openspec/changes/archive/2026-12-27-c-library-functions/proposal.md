# Proposal

## Why

C programs miss functions that went with cc65 or were never there: `fgets`, `fgetc`, the standard streams, `strncpy`, `strncmp`, `atoi`, `malloc`, `calloc` and `free`. The c-testsuite wants some, and a game with cards and contracts would.

## What Changes

- `<stdio.h>` has `fgetc`, `getc`, `fgets`, `stdin`, `stdout`, `stderr` and `EOF`.
- `<string.h>` has `strncpy`, `strncmp` and `strrchr`.
- `<stdlib.h>` has `atoi`, `malloc`, `calloc` and `free`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `c-runtime`: the functions and the heap.

## Impact

- `examples/src/lib`, `examples/lib/mcc`, `mcc` (the bounds of the heap), `features/c-testsuite.skip`, ADR 0166
