# 90. Mini-C self-hosting groundwork

Date: 2026-12-19

## Status

Accepted

## Context

The goal is an ANSI C89 (K&R second edition) compiler that compiles itself. `mcc`'s own source (`bin/mcc.c` and `src/mcc/*.c`, about 2,900 lines) needed object-like `#define`s, `main(argc, argv)`, `<string.h>`, `<stdlib.h>`, file streams, `fprintf`/`sprintf` with `%02X`, the `'\r'` escape and the memory manager, and defines 148 functions. This change closes those gaps and stops at the first real measurement: `mcc` compiles its own source, and we know how big the result is.

## Decision

- **Macros.** `#define NAME text` and `#undef`, object-like only. The text lives in aux bank 2; using a name pushes its text onto a small stack that `getch` reads before the file, so macros nest and a macro never expands inside itself. A function-like macro, a conflicting redefinition and every conditional directive stop with an error.
- **Names in bank 2.** Adding macros pushed the cc65-built `mcc` 1,690 bytes past `$C800`, so every name table (locals, tags, members, enums, typedefs, labels, macros, functions, globals) moved to fixed offsets in bank 2 (`names.c`), read back through four rotating buffers. The cc65-built `mcc` image is 39,678 bytes, inside `$0800`–`$C800`. Main memory keeps only the numbers that go with the names.
- **Limits.** 256 functions and globals, 64 enum constants, 32 typedef names, 64 types and 96 members.
- **Literals.** C89 typing: a decimal literal is the first of `int`, `long`, `unsigned long` that holds it; octal and hex literals may also be `unsigned`. This replaces the ADR 0089 rule that made decimal 32768–65535 `unsigned`. Octal literals and the escapes `\a \b \f \r \v \? \ooo \xhh` are added.
- **Startup.** `crt.asm` builds `argc` and `argv` from the typed line as `lib/go65/args.c` does (the command word copied, up to 8 more words split in place) and passes them to `main`; `main(void)` ignores them. `crt.asm` also saves the hardware stack pointer, so `exit` can return to the shell from anywhere.
- **Library.** `<string.h>` (8 functions), `<stdlib.h>` (`exit`), `<go65.h>` (`mm_stash`, `mm_fetch`) and file streams in `<stdio.h>` (`FILE`, `fopen fclose fread fwrite fputc fputs fprintf sprintf remove rename`) are assembly in `/lib/mcc`. The library keeps its pointers in zero page `$D0`–`$D7`, which the OS never uses.
- **Streams.** Four 16-byte records and four 256-byte buffers (one `SYSREAD` block each), reserved by `mcc` after the zeroed globals only when the source includes `<stdio.h>`. `fclose` and `exit` write out what a stream still holds.
- **One format engine.** `printf`, `fprintf` and `sprintf` share it. Output goes through a sink vector: console, stream, string, or a small buffer that pads a number to its field width (`%02X`, `%4d`). `%X` is new.
- **The self-compile.** The cc65-built `mcc` compiles `bin/mcc.c` without an error. Its output is about 84,800 bytes: roughly 74,700 bytes of code and 5,200 of data from 33,000 instructions, plus the library. The largest functions are `main` (6.6 KB), `statement` (5.1 KB), `next` (3.0 KB) and `define` (2.6 KB). That is 1.8 times the 47,104 bytes available.

## Consequences

- `mcc` compiles every C construct its own source uses. It cannot yet run itself: the output does not fit, and the next change has to make it fit, by denser code (the soft stack makes every operator push and pop), by splitting into passes that hand work over through temporary files, or both.
- The 1,088-byte stream area is reserved in any program that includes `<stdio.h>`; it is RAM after the globals, not image size.
- A decimal literal from 32768 to 65535 is now `long`, so `printf("%d", 40000)` prints differently, as it should in C89.
- Still missing for C89: function-like macros and the conditional directives, `float`/`double`, function pointers, old-style definitions, bit-fields, `getchar`/`scanf`/`fgets`, `malloc`, `<ctype.h>` and `<math.h>`.
