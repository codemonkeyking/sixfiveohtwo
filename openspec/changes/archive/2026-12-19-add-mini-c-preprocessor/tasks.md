# Tasks

## 1. cpp: text, object-like and function-like macros, includes

- [x] 1.1 `examples/bin/cpp.c`: read the file through a buffer, copy text to standard output, replace comments with a space, keep string and character literals, count lines, and report `file:line: message` errors.
- [x] 1.2 Object-like `#define` and `#undef` with the macro table in aux bank 2, the input stack and the no-self-replacement rule; a different redefinition is an error.
- [x] 1.3 `#include "name.h"` (nested, four deep, from the including file's directory) with `#line` markers, `<name.h>` passed through, `#line`, `#error`, and `#pragma` dropped with a warning.
- [x] 1.4 Function-like macros: argument collection (parentheses and strings respected), full expansion of each argument unless it is an operand of `#` or `##`, stringize, paste, `__LINE__`, `__FILE__`, `__STDC__`, and the argument-count error.

## 2. cpp: #if and the conditional directives

- [x] 2.1 `#ifdef`, `#ifndef`, `#else`, `#endif` with the 16-level state stack and the unmatched and unterminated errors.
- [x] 2.2 `#if` and `#elif`: the `long` expression evaluator (all C operators and `?:`, macro replacement first, unknown names 0), `defined NAME` and `defined(NAME)`, and the division-by-zero error.
- [x] 2.3 Run the c-testsuite directive and function-like-macro tests (the 29 on the skip list) through `cpp` and `mcc` now, before `mcc` is changed, and fix `cpp` until they pass or have a reason.

## 3. mcc: drop the macros

- [x] 3.1 Only once 2.3 is green: measure the cc65 image and the estimated overlay-compiled size before the change, for the ADR.
- [x] 3.2 Remove `define`, `undef`, `expand`, `macroname`, `findmacro`, the expansion stack, the macro tables and bank 2 macro text, and the include-file stack; keep `#include <name.h>`; add `#line` and the `run cpp first` errors; make `mcc x.i` write `x.asm`.
- [x] 3.3 Measure again; raise `MAXFUNCS` and `MAXGLOBS` to 256 if the cc65 build fits `$C800`, else leave them.

## 4. Tests

- [x] 4.1 Move the samples that use macros or quoted includes (`macros.c` and the others found by grep) to the two-step form and check their output is unchanged.
- [x] 4.2 `features/` scenarios for each requirement of both specs, including the error rows for `mcc` and a quoted-include error that names the included file.
- [x] 4.3 The self-compile through `cpp`, the stage-one compile of `hello.c`, and its comparison with the cc65-built `mcc`.
- [x] 4.4 The c-testsuite test runs `cpp` before `mcc`; take the tests that now pass off `c-testsuite.skip` and give the remaining directive tests a new reason.

## 5. Finish

- [x] 5.1 ADR 0093 and its index entries, `docs/mini-c.md` (preprocessor section, limits, the self-compile steps), the README if it mentions `#define`, and the deck sources `glance` (93 ADRs) and `next`.
- [x] 5.2 Run `make test`, `make lint`, `make bdd` and `make c-testsuite`.
