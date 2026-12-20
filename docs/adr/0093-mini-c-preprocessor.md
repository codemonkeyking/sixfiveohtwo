# 93. A separate preprocessor for mini-C

Date: 2026-12-19

## Status

Accepted

## Context

`mcc` expanded object-like macros itself: `define`, `undef`, `expand` and their tables came to about 3.1 KB of its estimated 57 KB of code, plus the include-file stack. After the c-testsuite run (ADR 0092), 29 of the 73 skipped tests needed what `mcc` lacked: function-like macros (14), `#if`, `#ifdef`, `#ifndef`, `#elif`, `#else` and `#endif` (15). Adding those to `mcc` would have made the compiler that already has to be squeezed into 47,104 bytes (ADR 0091) larger. A program cannot start another program and get control back, so a preprocessor cannot be called from inside `mcc`.

## Decision

- **Two programs, one redirect.** `cpp file.c > file.i` writes the preprocessed text to standard output (ADR 0068); `mcc file.i` writes `file.asm` beside it. `mcc` accepts `.c` or `.i`. `cpp` is a mini-C program, `examples/bin/cpp.c`, built by cc65 like `mcc.c`, so a later change can have `mcc` compile it.
- **What `cpp` does.** Object-like and function-like macros (arguments expanded first unless next to `#` or `##`; `#` makes a string; `##` joins tokens), `#undef`, `__LINE__`, `__FILE__`, `__STDC__`, `#if`/`#elif` with `defined`, `?:`, `&&`/`||` short-circuit and the C operators on a `long`, the other conditionals, `#include "name"` inlined from the including file's directory (four files deep), `#line` and `#error`. `#include <name>` passes through; `#pragma` is dropped. Comments become a space. Each directive line becomes a blank line or a `#line N "file"` marker, so every other line keeps its place.
- **Macros live in aux bank 2.** A macro's record (name, parameter count, text up to 150 bytes) is 192 bytes at `i * 192`, 256 macros, found through an 8-bit hash. Everything else is fixed: 8 parameters, 8 macros expanding inside one another, a 5 KB scratch pool for arguments and expansions, 16 nested conditionals, a 255-byte directive line.
- **`mcc` loses the macro code and the include stack.** It keeps `#include <name.h>` (reading the header from `/lib/mcc`) and gains `#line N "file"`. `#define`, `#undef`, `#if`..`#endif` and `#include "x"` stop with `run cpp first`. `NULL` is built into the lexer as 0, because `cpp` does not read the library headers and `stdio.h` could no longer define it.
- **The freed room.** The macro name table and macro text in bank 2 are gone. `mcc` now allows 250 functions and 250 globals (up from 192; counts are 8-bit and 255 means "none"), and the parameter-type table moved into the macro names' old place.
- **Measured.** The overlay-compiled `mcc` was 57,254 bytes of code and 5,754 of data before and is 53,910 and 5,543 after (63,008 to 59,453). The cc65 build of `mcc` had grown past the image limit; it fits again.

## Consequences

- The self-compile is two steps: `cpp stage/bin/mcc.c > stage/mcc.i`, then `mcc -overlay stage/mcc.i`. A source that has no macros or quoted includes, such as `hello.c`, still compiles with `mcc` alone.
- 23 skipped c-testsuite tests now pass (124 pass, 50 skipped). They found three `cpp` bugs the first scenarios missed: a `bol` flag cleared by an expansion, a lookahead character returned before the macro text it ended, and two tokens that a `##` paste left adjacent (`+` and `+` read as `++`).
- Not done, and still on the skip list: variadic macros (C99), `#pragma push_macro`, the predefined `__LP64__` family, and a macro over 150 bytes. Errors inside a directive name the directive's own line; an error in a macro call names the line the call ends on.
- `cpp` and `mcc` repeat the scanning of comments, strings and numbers, about 300 bytes `mcc` would not otherwise carry.
- `cpp` is a cc65 program for now; making `mcc` compile it is a later change.
