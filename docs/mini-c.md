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
- Types `int`, `char` (unsigned), `signed char`, `short`, `unsigned`, `long`, `unsigned long`, `void`, pointers, arrays, `struct`, `union` and `enum`; `typedef` names and casts `(type)e`. An `int` is 16 bits and a `long` 32.
- Locals, declared in any block (`int a = 1, *b = &a;`) or in a `for` header, visible to the end of the block. Globals, `static` and `extern`, initializers (`{1, 2}`, `"text"`, `&g`), and arrays up to two dimensions and more.
- Statements: expression, declaration, `if`/`else` (`else if` chains; an `else` goes with the nearest `if`), `while`, `do`/`while`, `for` (any clause may be empty), `switch` with `case` constants and `default` (fall-through as in C), `break`, `continue`, `return`, `goto` with labels, block, and the empty statement.
- Expressions, loosest first: comma, assignment (`=` `+=` `-=` `*=` `/=` `%=` `&=` `|=` `^=` `<<=` `>>=`), `a ? b : c`, `||`, `&&`, `|`, `^`, `&`, `==` `!=`, `<` `<=` `>` `>=`, `<<` `>>`, `+` `-`, `*` `/` `%`, unary `-` `+` `!` `~` `*` `&` `++` `--` `sizeof`, postfix `[i]` `++` `--`, calls, names, and number, character and string literals. Values are 16-bit signed unless the type is `unsigned` or `long`.
- `#include <name.h>` reads `/lib/mcc/name.h` and makes the output include `/lib/mcc/name.asm` once. `#include "name.h"` reads it from the source's directory. Includes nest two deep. `/* */` comments work; `//` does not.
- Anything else (`float`, `double`, `long long`, a struct passed by value, a preprocessor directive) stops with `unsupported: name`.

## Operator rules

- `/` truncates toward zero and `%` takes the sign of the left operand. `/` and `%` by zero give 0; the program does not stop.
- `>>` is arithmetic. A shift by 16 or more gives 0 (`-1` when `>>` shifts a negative value).
- Comparisons are signed. `==`, `!=`, `<`, `<=`, `>`, `>=`, `!`, `&&` and `||` give 1 or 0, and any non-zero value is true.
- `&&`, `||` and `?:` do not evaluate the side they do not need. Arithmetic wraps to 16 bits.
- `examples/mcc/ops.c` and `branch.c` print one line for each rule above.

## Pointers, loops, and switch

- `*p` and `p[i]` load and store one byte through a `char*` and two through any other pointer. `&x` takes the address of a local, a parameter, `*p` or `p[i]`. A pointer to a local dangles once its function returns.
- `p + n`, `n + p` and `p - n` scale by the size of what `p` points to (1 for `char`, 2 otherwise); `p - q` gives the distance in those units. Pointer comparisons are unsigned. `void*` can be passed and compared but not dereferenced or scaled.
- `sizeof` gives a constant (`char` 1, `int` and pointers 2, `long` 4, arrays and structs their full size); its operand is not evaluated. `++` and `--` step a pointer by the size of its target; a postfix form yields the old value.
- `break` leaves the nearest loop or `switch`; `continue` goes to the next test (the step of a `for`) of the nearest loop, even from inside a `switch`. A repeated `case`, a second `default`, and a `case` outside a `switch` are errors.
- `examples/mcc/loops.c`, `pointers.c` and `switch.c` print one line for each rule.

## Types and data

- Arithmetic converts to the common type: `char` to `int`, then `int` < `unsigned` < `long` < `unsigned long`. Unsigned `/`, `%`, `>>` and the compares are unsigned; a decimal literal from 32768 to 65535 is `unsigned`, and one that does not fit 16 bits is `long`. A cast to `char` keeps the low byte, and to `signed char` sign-extends it.
- An array decays to a pointer to its first element, so `a[i]`, `*(a + i)` and passing `a` to a function agree. `int a[] = {1, 2, 3}` and `char s[] = "hi"` take their length from the initializer.
- A `struct` or `union` has members at cumulative offsets (a union overlays them); `.` and `->` reach them, and `s = t` copies the bytes. A struct cannot be passed or returned by value; pass a pointer.
- A global without an initializer is zero at every start. Initialized globals sit in the program. Globals together are limited to about 40,000 bytes; a local frame is limited to 250 bytes, so put a big array at file scope.
- `case` labels, array lengths, enum values and global initializers may be constant expressions, with `sizeof`, enum names and casts.
- `examples/mcc/types.c`, `data.c`, `structs.c` and `goto.c` print one line for each rule.

## stdio

`#include <stdio.h>` gives `putchar(c)`, `puts(s)` and `printf(fmt, ...)` with `%d`, `%u`, `%x`, `%s`, `%c` and `%%`, and `%ld`, `%lu` and `%lx` for a `long`. A `\n` prints as a new line. Output goes through COUT, so redirection works.

## How the output works

The output starts with `.include "/lib/mcc/crt.asm"`, which loads at `$0800`, sets the soft stack, calls `F_main` and returns with RTS. It defines the helpers and these zero page names, all in `$C0`–`$CF` as for cc65 programs:

| Name | Address | Use |
| --- | --- | --- |
| `MCSP` | `$C0`/`$C1` | Soft stack pointer, from `$D000` down |
| `MCFP` | `$C2`/`$C3` | Frame pointer |
| `MCAC` | `$C4`/`$C5` | The value of the last expression, and the return value |
| `MCT0`–`MCT6` | `$C6`–`$CE` | Temporaries |

`MCHI`, the high word of a `long`, is an ordinary variable in `crt.asm`, not zero page.

The caller pushes each argument as a 16-bit word (a `long` as four bytes), left to right, loads A with the total bytes of arguments (a `long` is four), and JSRs `F_name`. A function saves `MCFP`, reserves its locals, and leaves with `JMP E_name`; the caller drops the arguments. The locals' size is the constant `FS_name`, defined after the body, so a local can be declared anywhere. An operator's left operand waits on the soft stack. String literals are collected in aux bank 3 as they are read and written after the code as `S_<n>` labels. Bank 3 is also hires page 2, so a picture left there is overwritten.

## Limits

15 characters per name, 32 variables in view, 40 functions and 40 globals per program, 48 types, 8 nested loops, 4 nested switches with 32 case labels at once, and 64 KiB of string literals. There is no `float`, `long long`, struct by value, function pointer, bit-field or preprocessor beyond `#include`. A native assembler comes in a later change; the one-pass design leaves room to split the compiler into passes that hand work over through temporary files.
