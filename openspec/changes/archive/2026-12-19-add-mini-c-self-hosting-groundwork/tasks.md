# Tasks

## 1. Lexer and literals

- [x] 1.1 `lex.c`: the C89 escapes (`\a \b \f \r \v \?`, `\ooo`, `\xhh`) in `escape()`; check `'\r'`, `'\101'` and `'\x41'`.
- [x] 1.2 `lex.c`: octal literals and C89 literal typing (decimal: `int`, `long`, `unsigned long`; octal and hex: `int`, `unsigned`, `long`, `unsigned long`); check `sizeof(40000)` is 4 and `sizeof(0x9C40)` is 2, and re-run every `examples/mcc` sample.
- [x] 1.3 `lex.c`: object-like `#define` and `#undef`, with macro text in aux bank 2 and expansion through the include stack; reject redefinition with different text, function-like macros and `#if`/`#ifdef`/`#ifndef`/`#elif`/`#else`/`#endif`; check nested macros, `#undef`, and an error line inside an expansion.

## 2. Startup and library

- [x] 2.1 `crt.asm`: build `argc`/`argv` from `$0600` and `ARGPTR` as `lib/go65/args.c` does, and call `F_main` with them; `int main(void)` keeps working; check `./args.asm one two`.
- [x] 2.2 `string.h`, `string.asm`: `strlen strcpy strcmp strcat strchr strstr memcpy memset`; check each result, including the not-found and equal cases.
- [x] 2.3 `stdio.asm`: one format engine with a console, stream or string sink; field widths, the `0` flag and `%X`/`%lX`; `fprintf` and `sprintf`; check `%02X`, `%04X`, `%2d`, `%4d` and `sprintf`.
- [x] 2.4 `stdio.h`, `stdio.asm`: `FILE`, `fopen` (`r`, `w`, `a`), `fclose`, `fread`, `fwrite`, `fputc`, `fputs`, `remove` and `rename` over the OS syscalls, with four 128-byte buffers after the globals (`MCFBUF`, reserved by the generator when `<stdio.h>` is included); check write, read back, rename, remove, and a missing file.
- [x] 2.5 `stdlib.h`, `stdlib.asm`: `exit` flushes and closes every stream and returns to the shell; check that output after `exit(0)` does not appear.
- [x] 2.6 `go65.h`, `go65.asm` in `/lib/mcc`: `mm_stash` and `mm_fetch` through the memory manager registers; check a round trip through bank 2.

## 3. Limits and self-compile

- [x] 3.1 `sym.c`: 160 functions, 160 globals (24-byte names), 64 enum constants, 32 typedef names; each overflow error names its limit; check a 150-function program, and that the cc65-built `mcc` still loads below `$C800` (if not, move the function and global name tables to aux bank 1).
- [x] 3.2 Compile `mcc`'s own source with `mcc` from a `/stage` copy; fix each small construct that fails and list the large ones in the ADR; check `/stage/bin/mcc.asm` is written without an error.
- [x] 3.3 Measure the self-compiled image with `internal/assemble` on the host: its size, or where it crosses `$C800` and the size per function; record the numbers in ADR 0090.

## 4. Tests and docs

- [x] 4.1 `features/mini-c.feature`: one scenario for each new requirement (escapes and octal, widths, macros and their errors, literal typing, argv, string functions, exit, file streams, sprintf, the memory manager, limits, self-compile); `features/godog_test.go` copies the new library files and stages the compiler source.
- [x] 4.2 ADR 0090 (the preprocessor, C89 literals, the library and streams, the limits, and the measured self-compiled size), the ADR README index and the `AGENTS.md` record list.
- [x] 4.3 `docs/mini-c.md` (macros, literals, argv, library, limits, bank 2 use) and the README line; the deck sources `glance` (90 ADRs), `next` and `examples`.
- [x] 4.4 Run `make test`, `make lint` and `make bdd`.
