# Proposal

## Why

The goal is an ANSI C89 (K&R second edition) compiler that can compile itself. Self-hosting comes first: it is a closed target, and it forces the library work every later C89 feature needs. Today `mcc` cannot read its own source. That source uses 81 object-like `#define`s, `main(argc, argv)`, `<string.h>`, `<stdlib.h>`, file streams, `fprintf`/`sprintf` with `%02X`, the `'\r'` escape, and `mm_fetch`/`mm_stash` from `<go65.h>`. It also defines 121 functions and about 101 file-scope variables, against limits of 40 and 40.

The self-compiled `mcc` will probably not fit in `$0800`–`$C800` (estimated at 60–80 KB against 47,104 bytes). This change stops once `mcc` compiles its own source and the real size is measured. Making the result fit (denser code, passes, or both) is the next change, and that measurement decides its design.

## What Changes

- **Preprocessor:** object-like `#define NAME text` and `#undef`. A function-like macro and the conditional directives stop with `unsupported`.
- **Literals:** C89 typing. A decimal literal that does not fit `int` is `long`; an octal or hexadecimal one is `unsigned` first. This replaces the current rule that makes decimal 32768–65535 `unsigned`. Octal literals, and the escapes `\a \b \f \r \v \? \ooo \xhh`, are added.
- **Startup:** `main(int argc, char* argv[])` gets the command word and up to 8 arguments, split the same way the cc65 programs split them.
- **Library in `/lib/mcc`:**
  - `<string.h>`: `strlen strcpy strcmp strcat strchr strstr memcpy memset`.
  - `<stdlib.h>`: `exit`.
  - `<stdio.h>`: file streams (`FILE`, `fopen fclose fread fwrite fputs fputc fprintf sprintf remove rename`).
  - `printf`: field widths, the `0` flag and `%X`.
  - `<go65.h>`: `mm_fetch` and `mm_stash`.
- **Limits:** room for at least 160 functions and 160 globals.
- **Milestone:** `mcc` compiles its own source (`bin/mcc.c` and `src/mcc/*.c`) without an error. The assembled size of the result is recorded in ADR 0090.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `mini-c`: the preprocessor, C89 literal typing and escapes, `argc`/`argv`, the new library functions, `printf` widths, larger limits, and compiling its own source.

## Impact

- **Compiler:** `examples/src/mcc/lex.c` (macros, literals, escapes), `sym.c` (limits), `parse.c`.
- **Runtime:** `examples/lib/mcc/crt.asm` (argv, `exit`), `stdio.asm` (streams, the format engine shared by `printf`/`fprintf`/`sprintf`), and new `string.h`, `string.asm`, `stdlib.h`, `stdlib.asm`, `go65.h`, `go65.asm`.
- **Tests:** `features/mini-c.feature`; `features/godog_test.go` copies the new library files.
- **Docs:** `docs/mini-c.md`, ADR 0090, and the deck sources.
- **Behavior change:** a decimal literal from 32768 to 65535 becomes `long`. `printf("%d", 40000)` was already wrong C and now prints differently.
