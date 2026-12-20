# Design

## Context

Today `lex.c` reads characters through `getch`, which first drains a stack of macro expansions (`xbuf`, up to `MAXMEXP` deep) and then the file stack `ins[]` (two deep). `directive()` handles `#include`, `#define` and `#undef`; macro names and texts live in aux bank 2 (`names.c`, `MACORG`). Measured on the overlay-compiled `mcc`: `define` 1,826 bytes, `expand` 424, `macroname` 341, `undef` 279, `findmacro` 159, `DNAME`/`SETDNAME` 104, plus parts of `getch`, `directive` and `ident`. The tables are about 600 bytes of main memory.

The OS cannot start a program and get control back (`SYSEXEC` replaces the running program), so `mcc` cannot run a preprocessor itself. Standard output redirection (`>`, ADR 0068) writes any program's output to a file, so the two steps chain in the shell.

## Goals / Non-Goals

**Goals:** `mcc` loses the macro and include-file code; a `cpp` program does the C89 preprocessing that the c-testsuite needs (function-like macros, `#if`, `#line`); errors still name the original file and line; the self-compile and all tests run through `cpp`.

**Non-Goals:** `mcc` running `cpp` for you; `cpp x.c | mcc` (mcc would need to read standard input); trigraphs and `#include` of a macro; `#pragma` semantics; `__DATE__` and `__TIME__`.

## Decisions

- **Two commands.** `cpp x.c > x.i`, then `mcc x.i` (which writes `x.asm`). A source with no macros and no quoted include still takes `mcc x.c` alone. `mcc` gives `run cpp first` for what it no longer handles, rather than a vague syntax error.
- **`cpp` is a mini-C program.** `examples/bin/cpp.c`, built with cc65 like `mcc` and compilable by `mcc` later. It reads with `fread` into its own buffer and writes with `putchar`, so redirection costs nothing extra. It must stay inside the mini-C subset (no function-like macros in its own source).
- **Text, not tokens.** `cpp` scans characters and keeps comments, strings and character literals intact (a comment becomes one space). Identifiers are looked up in a macro table kept in aux bank 2 through the memory manager, as `mcc`'s tables are: 256 macros, 120 bytes of text, 8 parameters.
- **Expansion.** An object-like macro pushes its text on an input stack; the names of the macros being expanded are marked, so a macro is not replaced inside its own text. A function-like macro collects its arguments (parenthesis depth, strings respected), expands each argument fully unless it is an operand of `#` or `##`, substitutes, and pushes the result back to be rescanned. Input stack: 8 levels.
- **`#if`.** Precedence-climbing evaluator over `long`, with `defined`, the unary and binary operators and `?:`; unknown names are 0 and division by zero is an error. Conditional state is a stack of 16 levels (taken, ever-taken, in-else).
- **Line markers.** `cpp` writes `#line N "file"` when it enters or leaves a file or skips a block, and otherwise emits a newline per consumed line so the numbers stay right without markers. `mcc` adds `#line` (name up to 72 characters, the size it already uses for paths); errors print that name.
- **What `mcc` keeps.** `#include <name.h>` (it picks the library), `#line`, comments and the quoted forms of nothing else. The file stack shrinks to one file and its directory buffer goes away.
- **`#pragma`.** Dropped with a warning on standard error. `#error` stops with its text.

## Risks / Trade-offs

- Two steps are less convenient than one. They are only needed when a source uses macros or quoted includes, and a later change can add `mcc` reading standard input.
- Comment, string and number scanning exists in both programs; about 300 bytes of duplication that `mcc` would not otherwise pay.
- `cpp` is new code with its own bugs; the c-testsuite's 29 directive tests and the existing macro samples are the check, and every sample that uses a macro must produce the same assembly as before.
- The gain is room, not a changed outcome: the self-compiled `mcc` already fits through overlays. Task 4.4 measures how much, and the limits go back to 256 only if the cc65 build has it.
