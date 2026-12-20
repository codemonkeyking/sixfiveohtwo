# Design

## Context

`mcc` is one pass: the lexer feeds the parser, which writes assembly as it goes (ADR 0086–0089). Its own source is about 2,860 lines in `bin/mcc.c` plus seven `src/mcc/*.c` files that it `#include`s by relative path. A survey of that source found what it needs that mcc lacks:

- **Preprocessor:** 81 `#define`s, all a number or a string, with no function-like macros and no conditional directives.
- **Lexer:** `'\r'` (once).
- **Startup:** `main(argc, argv)`.
- **Library:** `string.h` (7 functions), `exit`, files (`fopen fclose fread fputs fprintf sprintf remove rename`), `%02X`/`%04X`, and `mm_fetch`/`mm_stash`.
- **Tables:** 121 functions and about 101 file-scope variables.

The OS gives a program the typed line at `$0600`, with `ARGPTR` (`$AE`) pointing past the command word. Files go through `SYSOPEN`/`SYSREAD`/`SYSWRITE`/`SYSCLOSE` with 256 bytes at a time in `IOBUF` (`$0400`), handles 0–3 in `FD`, and `SYSREMOVE`/`SYSRENAME`. The memory manager registers are at `$D080`.

## Goals / Non-Goals

**Goals:**
- mcc compiles its own source without an error.
- The assembled size of that output is measured and recorded, to choose the design of the next change.
- Every addition is plain C89 behavior, so later programs benefit too.

**Non-Goals:**
- Running the self-compiled `mcc`. It is expected not to fit; the next change makes it fit.
- Function-like macros, `#if` and kin, `stdin` reads, `malloc`, `float`, function pointers.
- Better code generation.

## Decisions

- **Macros in the lexer.**
  - **Storage:** a `#define` stores its name in a small table and its raw text in aux bank 2, behind the string pool's bank 3, so 81 macros cost little main memory.
  - **Expansion:** when `ident()` reads a macro name, the lexer pushes the macro's text as an input source on the existing include stack, with a flag naming the macro so it cannot expand inside itself. Reading then continues as from a file, so a macro naming another macro just works.
  - **Line numbers:** errors inside an expansion report the line of the macro use.
  - **Rejected:** a separate preprocessing pass over a temporary file. It is simpler, but doubles the file I/O and the work for every compile.
- **Bank 2 is the compiler's.** mcc already overwrites hires page 2 (bank 3) with the string pool. Macro text and every name table (locals, tags, members, enums, typedefs, labels, macros, functions, globals) live in bank 2 too, so hires page 1 is overwritten as well. The tables sit at fixed offsets in a new `names.c` and come back through four rotating name buffers. The docs say so.
- **Literal typing.** `number()` already reads a 32-bit value and suffixes. The rule changes to C89 (decimal: `int`, `long`, `unsigned long`; octal and hex: `int`, `unsigned`, `long`, `unsigned long`). A leading `0` starts an octal literal. `escape()` gains the C89 escapes, with `\ooo` up to three digits and `\xhh` up to the byte.
- **argv like the cc65 programs.** `crt.asm` builds `argv` before calling `F_main`, the same way `lib/go65/args.c` does: it copies the command word, splits the rest of the line at `$0600` in place on spaces (at most 8 arguments), and ends the array with a null pointer. It pushes `argc` and `argv` as for any call, with A = 4. A `main(void)` ignores them; the caller drops them either way.
- **FILE is a small table.** `stdio.h` declares `typedef struct mcfile FILE;` as an opaque type. `stdio.asm` holds four 16-byte records (handle, mode, bytes buffered, read position, buffer address) and four 256-byte buffers, one block each because `SYSREAD` always returns up to 256 bytes. When the source includes `<stdio.h>`, the generator reserves those 1,088 bytes after the zeroed globals and defines `MCFBUF` and `MCFTAB` there, so they add nothing to the program image. The library keeps its own pointers in zero page `$D0`–`$D7`, which the OS never uses.
  - **Writes:** `fputc`, `fputs`, `fwrite` and `fprintf` fill the buffer and flush it through `IOBUF` with `SYSWRITE` when it is full, on `fclose` and on `exit`.
  - **Reads:** `fread` refills through `SYSREAD`.
  - **Not included:** `stdin`, `stdout`, `stderr`, and `getc`/`fgets` for now (mcc uses none).
- **One format engine.** `printf`, `fprintf` and `sprintf` share the conversion code in `stdio.asm`. The sink is a vector set by the entry point: the console (COUT), a stream, or a pointer that `sprintf` advances and ends with a NUL. Width and the `0` flag are parsed before the conversion. `%X` is `%x` with upper-case digits.
- **The string functions** are hand-written 6502 in `string.asm`, so they do not depend on code density.
- **`exit`** closes every stream (flushing buffers), restores the stack pointer saved by `MCSTART`, and returns to the shell with RTS.
- **`go65.h` for mcc** is a new header in `/lib/mcc/` with the two memory manager calls, written against `MMMAIN`…`MMCMD`. The cc65 `include/go65.h` stays separate. mcc's own source keeps `#include <go65.h>`, which resolves to whichever compiler builds it.
- **Limits.**
  - **New sizes:** 256 functions and 256 globals (mcc's own source has 148 definitions plus 25 library declarations), 64 enum constants, 32 typedef names, 64 types and 96 members.
  - **Names:** the name tables are in aux bank 2, so only the numbers that go with them stay in main memory. Without that the cc65-built mcc overflowed `$C800` by 1,690 bytes; with it the image is 39,678 bytes.
- **The self-compile check.** The test copies `bin/mcc.c` and `src/mcc/` to `/stage` in the root, so the output (`/stage/bin/mcc.asm`) cannot be mistaken for the `/bin/mcc` command. The size is measured on the host with `internal/assemble`: the end address of the image, or, if it passes `$FFFF`, the label where it crosses `$C800` and the size per function.

## Risks / Trade-offs

- [Other constructs in mcc's source fail] → The survey covered directives, calls and formats only. Self-compiling will find the rest; fix them in this change when they are small, and list them for the next one when they are not.
- [The cc65-built mcc grows past `$C800`] → The library is assembly that is included only in generated programs, not in mcc. Only the lexer and the tables grow. Moving name tables to bank 1 is the fallback.
- [C89 literal typing changes old output] → Only programs that print a decimal literal from 32768 to 65535 with `%d` or `%u` change, and that was already wrong C. The samples are checked.
- [Macro text in bank 2 costs a memory-manager call per character] → Fetch the text 32 bytes at a time into the include stack's buffer, as files are read.
- [Stream buffers take 1,088 bytes of RAM in every program that includes `<stdio.h>`] → They live after the globals, not in the image, and are zeroed with them; a program that never opens a file only loses that RAM.
