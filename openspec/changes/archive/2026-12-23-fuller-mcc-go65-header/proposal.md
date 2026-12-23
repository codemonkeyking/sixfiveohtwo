# Proposal

## Why

`cc` inside the machine cannot build a C program that draws or makes sound: `mcc`'s `<go65.h>` has four functions and no register names, while the cc65 header has 55 functions and 146 macros. `cc xmas.c` was the first thing a user tried, and it failed.

## What Changes

- `<go65.h>` under `/lib/mcc` declares the kernal, sprite, shape, sound and memory-manager functions of the cc65 header, with the same names and arguments, backed by assembly in `go65.asm`.
- `cpp` reads a header's macros from `/lib/mcc/name.def` when it meets `#include <name.h>`, so `SNDCTL`, `KEYLAT` and the other register names work. The `#include` line still passes through to `mcc`.
- `mcc` accepts 9 parameters (`mm_rectkey` has 9; the limit is 8).
- A static local in a function with a long name no longer produces an undefined label.
- The compiler's own tools move to a small new header, `<go65sys.h>`, so they do not carry the bindings.
- `cc carols.c` builds the carols player inside the machine, and it plays the same notes as the cc65 build.

**Out of scope: `xmas.c`.** With stubs for the library and larger tables, `mcc` compiled it to 38,651 bytes plus 14,903 of zeroed data: 53,554 against the 45,312 a program may use. It also needs more than 64 types, 210 globals and 256 macros. It needs `xmas` made smaller or `mcc`'s output about a sixth denser, which is a change of its own. `xmas` still runs through cc65.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: `<go65.h>` binds the kernal and hardware; 9 parameters; long static-local names.
- `mini-c-preprocessor`: macros of a system header.
- `cc-driver`: building a sound program from its C source.

## Impact

- `examples/lib/mcc/` (`go65.h`, `go65.asm`, new `go65.def`, `go65sys.h`, `go65sys.asm`), `include/go65sys.h`, the `clib` target.
- `examples/bin/cpp.c`, `examples/src/mcc/`, and the include line of `mcc.c`, `cpp.c`, `asm.c`, `cc.c` and `make.c`.
- `docs/mini-c.md`, `docs/c.md`, a new ADR, and the deck. No memory-map change and no new dependency.
