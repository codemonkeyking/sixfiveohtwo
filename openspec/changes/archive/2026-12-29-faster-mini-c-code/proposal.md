# Proposal

## Why

`mcc` writes a chain of helper calls that move every value through `MCAC` in memory, so C runs far slower than assembly by hand. A sieve of 1,024 flags takes 1,798,577 cycles from C and 138,812 by hand; a loop that adds 200 bytes takes 81,886 and 2,640. The same loops written the way a compiler of one pass could write them take 264,016 and 7,254.

## What Changes

- `register` counts: up to eight `char`, `int` or pointer variables of a function live in zero page, and code uses them there. Today `mcc` ignores the word.
- **BREAKING**: `&` on a `register` variable is an error, as in C89.
- Bytes are worked on in A, without `MCAC` and helpers, as long as the value allows it.
- A comparison in a test branches on the flags of a `CMP`, without making 0 or 1 first.
- `++`, `--`, `+= 1` and `-= 1` on a variable are `INC` and `DEC` where it is stored.
- An array with a byte index is read and written with `LDA table,Y`.
- `dbx` and the editor's debugger show `register` variables.
- The busiest functions of `cpp`, `mcc` and `asm` use `register`, so builds are faster.
- Eight small C89 programs measure cycles and bytes, so that neither gets worse unseen.

No option turns this on. No program in `examples/bin` may get larger from it.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: `register` places variables in zero page; requirements for byte code, tests, increments, indexing, speed and size; helpers are no longer required where code in place is shorter.
- `c-debugger`: `print` shows `register` variables, in callers too.

## Impact

- `examples/src/mcc/` (`gen.c`, `parse.c`, `sym.c`, `lex.c`), `examples/src/lib/crt.asm`, and all prebuilt images (`make tools`).
- `crates/debug` and `crates/dap` for the new note of `mcc -g`.
- Zero page `$60`–`$6F` belongs to C programs that use `register`: `docs/memory-map.md`, `docs/mini-c.md`, the deck, and a new ADR.
- Assembly added to a C program with `#include "x.asm"` must keep `$60`–`$6F`. Its own `$D8`–`$FF` stays as it is.
