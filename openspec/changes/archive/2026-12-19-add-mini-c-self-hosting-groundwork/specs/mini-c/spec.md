## MODIFIED Requirements

### Requirement: The mini-C subset
mcc MUST accept function definitions and prototypes with parameters, `void` returns, locals, calls, `return`, the types, expressions and statements defined in the requirements below, and decimal, octal, hexadecimal, character and string literals. Character and string literals MUST accept the C89 escapes `\a \b \f \n \r \t \v \\ \' \" \?`, octal `\ooo` and hexadecimal `\xhh`. Parameters and locals MUST be private to each call. Anything outside the subset MUST stop with `unsupported: name`.

#### Scenario: Locals and arithmetic
- **GIVEN** a function `int add(int a, int b) { int s; s = a + b; return s; }`
- **WHEN** `main` prints `add(40, 2) - 1` with `%d`
- **THEN** the screen shows `41`

#### Scenario: Nested calls keep their arguments
- **GIVEN** the function `add` above
- **WHEN** `main` prints `add(add(1, 2), add(3, 4))` with `%d`
- **THEN** the screen shows `10`

#### Scenario: Octal literals and escapes
- **WHEN** `main` prints `0777`, `'\r'`, `'\101'` and `'\x41'` with `%d`, `%d`, `%c` and `%c`
- **THEN** the screen shows `511`, `13`, `A` and `A`

### Requirement: printf prints the wider types
`printf` MUST accept `%u`, `%x`, `%X`, `%ld`, `%lu`, `%lx` and `%lX` beside `%d`, `%s`, `%c` and `%%`, taking two bytes for the short conversions and four for the long ones. A decimal field width MUST pad on the left with spaces, or with zeros after a `0` flag, and MUST NOT cut a longer value.

#### Scenario: Hexadecimal and long
- **WHEN** `main` prints `255` with `%x` and `70000` as a `long` with `%lu`
- **THEN** the screen shows `ff` and `70000`

#### Scenario: Widths and upper case
- **WHEN** `main` prints `10`, `10`, `300` and `-5` with `%02X`, `%04X`, `%2d` and `%4d`
- **THEN** the screen shows `0A`, `000A`, `300` and `  -5`

## ADDED Requirements

### Requirement: Object-like macros
`#define NAME text` MUST replace each later `NAME` token with `text` until the end of the source or an `#undef NAME`. The text MAY hold any tokens and MAY name other macros, which MUST be replaced in turn, and a macro MUST NOT be replaced inside its own text. A macro defined twice with different text, a function-like macro, and `#if`, `#ifdef`, `#ifndef`, `#elif`, `#else`, `#endif` MUST be errors.

#### Scenario: Constants and nested macros
- **GIVEN** `#define BASE 256` and `#define TOP (BASE + 1)`
- **WHEN** `main` prints `TOP` and `sizeof(char[BASE])` with `%d`
- **THEN** the screen shows `257` and `256`

#### Scenario: undef
- **GIVEN** `#define N 1`, then `#undef N`, then `int N = 7;`
- **WHEN** `main` prints `N`
- **THEN** the screen shows `7`

#### Scenario: Function-like macro is rejected
- **GIVEN** a source whose line 1 is `#define SQ(x) ((x) * (x))`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:1: unsupported: function-like macro`

### Requirement: Integer literal types follow C89
A decimal literal without a suffix MUST be `int` when it fits, else `long`, else `unsigned long`. An octal or hexadecimal literal MUST be the first of `int`, `unsigned`, `long`, `unsigned long` that holds it. A `u` or `l` suffix MUST select the first fitting type of that kind.

#### Scenario: Large decimal literals are long
- **WHEN** `main` prints `sizeof(40000)`, `sizeof(0x9C40)` and `40000` with `%d`, `%d` and `%ld`
- **THEN** the screen shows `4`, `2` and `40000`

### Requirement: main receives argc and argv
A `main` declared `int main(int argc, char* argv[])` MUST receive the number of words on the command line and an array of pointers to them, NUL-terminated, followed by a null pointer. `argv[0]` MUST be the command word. Words MUST be split on spaces, at most 8 after the command word. `int main(void)` MUST still work.

#### Scenario: Arguments
- **GIVEN** `args.c` that prints `argc` and then every `argv[i]` on its own line
- **WHEN** the operator runs `./args.asm one two`
- **THEN** the screen shows `3`, `./args.asm`, `one` and `two`

### Requirement: string.h and stdlib.h
`<string.h>` MUST declare `strlen`, `strcpy`, `strcmp`, `strcat`, `strchr`, `strstr`, `memcpy` and `memset` with their C89 results. `<stdlib.h>` MUST declare `exit(status)`, which MUST flush and close every open stream and return to the shell.

#### Scenario: String functions
- **WHEN** a program copies `"ab"` into a buffer, appends `"cd"`, and prints `strlen`, `strcmp("ab", "ac") < 0`, `strchr(buf, 'c') - buf` and `strstr(buf, "bc") - buf`
- **THEN** the screen shows `abcd`, `4`, `1`, `2` and `1`

#### Scenario: exit stops the program
- **WHEN** a program prints `a`, calls `exit(0)`, and then prints `b`
- **THEN** the screen shows `a` and not `b`

### Requirement: File streams
`<stdio.h>` MUST declare `FILE`, `fopen`, `fclose`, `fread`, `fwrite`, `fputc`, `fputs`, `fprintf`, `sprintf`, `remove` and `rename`, working on the mounted root through the OS syscalls. `fopen` MUST accept modes `"r"`, `"w"` and `"a"`, and MUST return a null pointer when the file cannot be opened or four streams are already open. `fprintf` and `sprintf` MUST accept every conversion `printf` accepts. `fclose` MUST write out anything still buffered.

#### Scenario: Write, read back, rename, and remove
- **WHEN** a program writes `n=42` with `fprintf` to `out.txt`, closes it, reads it back with `fread` and prints it, renames it to `new.txt`, and removes `new.txt`
- **THEN** the screen shows `n=42`
- **AND** there is no `out.txt` and no `new.txt`

#### Scenario: sprintf
- **WHEN** a program runs `sprintf(buf, "%s-%04X", "id", 255)` and prints `buf`
- **THEN** the screen shows `id-00FF`

#### Scenario: A missing file
- **WHEN** a program prints whether `fopen("nosuch.txt", "r")` is a null pointer
- **THEN** the screen shows `1`

### Requirement: The memory manager from C
`<go65.h>` MUST declare `mm_stash(main, bank, off, len)` and `mm_fetch(main, bank, off, len)`, which copy `len` bytes between main memory and aux bank 1–3 and return 0, or non-zero for a bad bank.

#### Scenario: Round trip through a bank
- **WHEN** a program stashes `"bank"` into bank 2 at offset 0, fetches it into a zeroed buffer, and prints it
- **THEN** the screen shows `bank`

### Requirement: Program limits
mcc MUST accept at least 160 functions, 160 file-scope variables, 64 enum constants and 32 typedef names in one program. Going past a limit MUST be an error that names it.

#### Scenario: Many functions
- **GIVEN** a source with 150 small functions that `main` calls
- **WHEN** it is compiled and run
- **THEN** the program prints the sum of their results

### Requirement: mcc compiles its own source
mcc MUST compile its own source, `bin/mcc.c` with the `src/mcc/` files it includes, without an error, writing `mcc.asm` beside it.

#### Scenario: Self-compile
- **GIVEN** a root with a copy of `bin/mcc.c` and `src/mcc/` under `/stage`, and the `/lib/mcc` library
- **WHEN** the operator enters `mcc /stage/bin/mcc.c`
- **THEN** no error appears
- **AND** `/stage/bin/mcc.asm` exists
