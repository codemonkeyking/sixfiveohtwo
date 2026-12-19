# Mini-C

`mcc` is a small C compiler that runs on the 6502 inside the machine ([ADR 0086](adr/0086-mini-c-compiler.md)). It reads a `.c` file and writes 6502 assembly that the shell already runs, so there is no link step. It sits alongside the cc65 support ([C programs](c.md)) until it can replace it.

## Use

```text
/$ mcc mcc/hello.c
/$ ./mcc/hello.asm
Hello, World!
answer: -8 x%
```

`mcc file.c` writes `file.asm` beside the source. It writes `file.asm.tmp` first and renames it over `file.asm` only after the whole compile succeeds, so a failed compile leaves the old `file.asm` alone and no `.tmp` behind. The first error stops the compile and prints as `file.c:line: message`. `make run` mounts `examples/`, which has everything `mcc` needs: `bin/mcc.c`, `src/mcc/` and `lib/mcc/`. Any other root needs copies of those. The first run compiles `mcc` itself with cc65 and caches it.

## The subset

- Functions with parameters, and prototypes. `main` is required and returns when the program ends.
- Types `int` and `char`, `void`, and pointers. Every value is 16 bits; a `char` variable keeps its low byte.
- Locals, declared in any block (`int a = 1, *b = &a;`) or in a `for` header, visible to the end of the block. No globals.
- Statements: expression, declaration, `if`/`else` (`else if` chains; an `else` goes with the nearest `if`), `while`, `do`/`while`, `for` (any clause may be empty), `switch` with `case` constants and `default` (fall-through as in C), `break`, `continue`, `return`, block, and the empty statement.
- Expressions, loosest first: comma, assignment (`=` `+=` `-=` `*=` `/=` `%=` `&=` `|=` `^=` `<<=` `>>=`), `a ? b : c`, `||`, `&&`, `|`, `^`, `&`, `==` `!=`, `<` `<=` `>` `>=`, `<<` `>>`, `+` `-`, `*` `/` `%`, unary `-` `+` `!` `~` `*` `&` `++` `--` `sizeof`, postfix `[i]` `++` `--`, calls, names, and number, character and string literals. Values are 16-bit signed.
- `#include <name.h>` reads `/lib/mcc/name.h` and makes the output include `/lib/mcc/name.asm` once. `#include "name.h"` reads it from the source's directory. Includes nest two deep. `/* */` comments work; `//` does not.
- Anything else (`goto`, `struct`, `unsigned`, `static` and so on) stops with `unsupported: name`.

## Operator rules

- `/` truncates toward zero and `%` takes the sign of the left operand. `/` and `%` by zero give 0; the program does not stop.
- `>>` is arithmetic. A shift by 16 or more gives 0 (`-1` when `>>` shifts a negative value).
- Comparisons are signed. `==`, `!=`, `<`, `<=`, `>`, `>=`, `!`, `&&` and `||` give 1 or 0, and any non-zero value is true.
- `&&`, `||` and `?:` do not evaluate the side they do not need. Arithmetic wraps to 16 bits.
- `examples/mcc/ops.c` and `branch.c` print one line for each rule above.

## Pointers, loops, and switch

- `*p` and `p[i]` load and store one byte through a `char*` and two through any other pointer. `&x` takes the address of a local, a parameter, `*p` or `p[i]`. A pointer to a local dangles once its function returns.
- `p + n`, `n + p` and `p - n` scale by the size of what `p` points to (1 for `char`, 2 otherwise); `p - q` gives the distance in those units. Pointer comparisons are unsigned. `void*` can be passed and compared but not dereferenced or scaled.
- `sizeof` gives a constant (`char` 1, everything else 2); its operand is not evaluated. `++` and `--` step a pointer by the size of its target; a postfix form yields the old value.
- `break` leaves the nearest loop or `switch`; `continue` goes to the next test (the step of a `for`) of the nearest loop, even from inside a `switch`. A repeated `case`, a second `default`, and a `case` outside a `switch` are errors.
- `examples/mcc/loops.c`, `pointers.c` and `switch.c` print one line for each rule.

## stdio

`#include <stdio.h>` gives `putchar(c)`, `puts(s)` and `printf(fmt, ...)` with `%d`, `%s`, `%c` and `%%`. A `\n` prints as a new line. Output goes through COUT, so redirection works.

## How the output works

The output starts with `.include "/lib/mcc/crt.asm"`, which loads at `$0800`, sets the soft stack, calls `F_main` and returns with RTS. It defines the helpers and these zero page names, all in `$C0`–`$CF` as for cc65 programs:

| Name | Address | Use |
| --- | --- | --- |
| `MCSP` | `$C0`/`$C1` | Soft stack pointer, from `$D000` down |
| `MCFP` | `$C2`/`$C3` | Frame pointer |
| `MCAC` | `$C4`/`$C5` | The value of the last expression, and the return value |
| `MCT0`–`MCT6` | `$C6`–`$CE` | Temporaries |

The caller pushes each argument as a 16-bit word, left to right, loads A with the count, and JSRs `F_name`. A function saves `MCFP`, reserves its locals, and leaves with `JMP E_name`; the caller drops the arguments. The locals' size is the constant `FS_name`, defined after the body, so a local can be declared anywhere. An operator's left operand waits on the soft stack. String literals are collected in aux bank 3 as they are read and written after the code as `S_<n>` labels. Bank 3 is also hires page 2, so a picture left there is overwritten.

## Limits

15 characters per name, 32 variables in view, 40 functions per program, 8 nested loops, 4 nested switches with 32 case labels at once, and 64 KiB of string literals. There are no arrays, structs, globals, `goto` or `unsigned` yet. Those and a native assembler come in later changes; the one-pass design leaves room to split the compiler into passes that hand work over through temporary files.
