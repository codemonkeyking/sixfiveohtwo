# Proposal

## Why

mini-C needs a real C preprocessor: function-like macros with `#` and `##`, and `#if`, `#elif`, `#ifdef`, `#ifndef`, `#else` and `#endif`. 29 of the 73 skipped c-testsuite tests are stopped by exactly these (15 conditionals, 14 function-like macros), and C89 code in general depends on them. Adding them to `mcc` would make it bigger when it is already short of room, so they go in a separate program, `cpp`, and the macro code `mcc` has today moves there too.

`#define`, `#undef` and the macro expander are a self-contained job inside `mcc`'s lexer, and `mcc` is short of room: the cc65-built image had to give up table sizes to stay under `$C800`, and the self-compile needs overlays. Measured on the overlay-compiled `mcc` (57,263 bytes estimated), `define`, `expand`, `macroname`, `undef`, `findmacro` and the name accessors alone are 3,100 bytes, and the macro parts of `getch`, `directive` and `ident` add roughly another 1,000, so about 7% of the code and 600 bytes of tables. Moving them into a separate preprocessor frees that room, and the new directives cost `mcc` nothing, since `cpp` gets its own 47 KB.

## What Changes

- New program `/bin/cpp` (`examples/bin/cpp.c`, written in mini-C so `mcc` can compile it): `cpp file.c > file.i` writes the preprocessed source to standard output. It does:
  - **Function-like macros**, with `#` (stringize), `##` (paste), `__LINE__`, `__FILE__` and `__STDC__`, and the object-like macros and `#undef` that `mcc` has today.
  - **Conditionals**: `#if` and `#elif` with integer constant expressions and `defined`, `#ifdef`, `#ifndef`, `#else` and `#endif`.
  - **The rest**: `#error`, `#line`, and inlining `#include "name.h"`. `#include <name.h>` lines pass through for `mcc`, and `#pragma` is dropped with a warning.
- `mcc` drops its macro code, tables and the include-file stack, and gets `#line N "file"` so errors still name the original file and line. `#define`, `#undef` and the conditional directives become `run cpp first` errors; `#include <name.h>` stays.
- The compiler is built in two steps: `cpp stage/bin/mcc.c > stage/mcc.i`, then `mcc stage/mcc.i`.
- With the room gained, the cc65-built `mcc` gets its limits back (256 functions and globals).
- The c-testsuite tests that now pass (up to the 29 above) come off the skip list, and the suite runs `cpp` before `mcc`.

## Capabilities

### New Capabilities
- `mini-c-preprocessor`: the `cpp` program and what it accepts.

### Modified Capabilities
- `mini-c`: macros and quoted includes leave `mcc`; `#line` is accepted; the self-compile goes through `cpp`.

## Impact

- New: `examples/bin/cpp.c`, scenarios, ADR 0093. Changed: `examples/bin/mcc.c`, `examples/src/mcc/lex.c`, `names.c`, `docs/mini-c.md`, `features/`.
- A program that uses `#define` or `#include "x"` now needs two commands. A program that uses neither, like `hello.c`, still compiles with `mcc` alone.
- `mcc` itself still has to build with `cc65`, which has its own preprocessor, so the split does not change how the first stage is built.
