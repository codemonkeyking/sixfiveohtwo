# Mini-C

`mcc` is a small C compiler that runs on the 6502 inside the machine ([ADR 0086](adr/0086-mini-c-compiler.md)). It reads a `.c` file and writes 6502 assembly that the shell already runs, so there is no link step. It builds every C program of the machine, itself too ([C programs](c.md), [ADR 0159](adr/0159-no-more-cc65.md)).

## Use

```text
/$ mcc mcc/hello.c
/$ ./mcc/hello.asm
Hello, World!
answer: -8 x%
```

`mcc file.c` (or `file.i`, see [the preprocessor](#the-preprocessor)) writes `file.asm` beside the source. It writes `file.asm.tmp` first and renames it over `file.asm` only after the whole compile succeeds, so a failed compile leaves the old `file.asm` alone and no `.tmp` behind. The first error stops the compile and prints as `file.c:line: message`. `make run` mounts `examples/`, which has everything `mcc` needs: `bin/mcc`, `bin/mcg65` and `lib/mcc/`. Any other root needs copies of those.

### Two halves

The compiler is two programs ([ADR 0206](adr/0206-a-compiler-in-two-halves.md)). `mcc` reads C and writes an intermediate form, `file.ir`, that knows no processor. Then it starts `mcg65` in its place, which writes the assembly and removes `file.ir`. To the shell this is one command with one status. Loading the second half and the file between them cost time: `hello.c` takes 6.9 million cycles, where one program took 6.0, and `xmas.c` 323 million, 8% more.

- `mcc -i file.c` stops at `file.ir`, and `mcg65 file.ir` goes on from there. `cargo run -p six-examples --bin six-ir examples/file.ir` on the host prints the form as text. Its records are described in `examples/src/mcc/ir.c`.
- `mcc -65c02 file.c` writes assembly for the 65C02, as does `cc -S -65c02 file.c`. The library stays 6502 code, which runs there. The machine is a 6502 and `asm` does not know these instructions, so only the host assembler builds it, with `Options::cmos`; `crates/compare` does ([processors.md](processors.md)).
- [mcc-68000.md](mcc-68000.md) is the plan for a second half for the 68000.

## The preprocessor

`cpp` is a separate program, written in mini-C ([ADR 0093](adr/0093-mini-c-preprocessor.md)). It expands macros and conditionals and writes the result to standard output, which a redirect puts in a file for `mcc`:

```text
/$ cpp mcc/macros.c > macros.i
/$ mcc macros.i
/$ ./macros.asm
```

- `#define NAME text` and `#define NAME(a, b) text`: the arguments are expanded first unless they sit next to `#` (make a string) or `##` (join two tokens). A macro is not replaced inside its own text, nor inside a string or character literal. Defining a name twice with different text is an error. `#undef`, `__LINE__`, `__FILE__` and `__STDC__` work.
- `#if` and `#elif` take an integer constant expression: `defined NAME`, `defined(NAME)`, the C operators on a `long`, `?:`, character constants, and macro replacement; an unknown name is 0. `#ifdef`, `#ifndef`, `#else` and `#endif` nest 16 deep.
- `#include "name.h"` is replaced by the text of `name.h`, read from the including file's directory, four files deep. `#include <name.h>` passes through for `mcc`. `#error` stops, `#line` sets the line and file, and `#pragma` is dropped, but for `paged` and `resident` ([below](#overlays)).
- Comments become a space, and every directive line becomes a blank line or a `#line N "file"` marker, so `mcc` reports errors against the original file and line.

At `#include <name.h>`, `cpp` passes the line through and then reads the macros in `/lib/mcc/name.def`, if there is such a file. `six.def` holds the register names, such as `SNDCTL` and `KEYLAT`, so a program that uses them goes through `cpp`, as `cc` does by itself. It uses 161 of the 512 macros.

Limits: 512 macros of up to 219 bytes of text, 8 parameters, 8 macros expanding inside one another, a 255-byte directive line. Variadic macros are not supported.

`cpp` is itself in the mini-C subset ([ADR 0094](adr/0094-compile-cpp-with-mcc.md)); `make tools` builds it.

## The subset

- Functions with parameters, prototypes, also inside a function, and `extern` there too. `main` is required and returns when the program ends.
- Types `int`, `char` (unsigned), `signed char`, `short`, `unsigned`, `long`, `unsigned long`, `void`, pointers, arrays, pointers to functions and arrays (`int (*f[4])(char*)`), `struct`, `union` and `enum`; `typedef` names and casts `(type)e`. An `int` is 16 bits and a `long` 32.
- Locals, declared in any block (`int a = 1, *b = &a;`) or in a `for` header, visible to the end of the block, as are the tags, `typedef` names and `enum` constants of a block. Globals, `static` and `extern`, initializers (`{1, 2}`, `"text"`, `&g`, `f`), and arrays up to two dimensions and more.
- Statements: expression, declaration, `if`/`else` (`else if` chains; an `else` goes with the nearest `if`), `while`, `do`/`while`, `for` (any clause may be empty), `switch` with `case` constants and `default` (fall-through as in C), `break`, `continue`, `return`, `goto` with labels, block, and the empty statement.
- Expressions, loosest first: comma, assignment (`=` `+=` `-=` `*=` `/=` `%=` `&=` `|=` `^=` `<<=` `>>=`), `a ? b : c`, `||`, `&&`, `|`, `^`, `&`, `==` `!=`, `<` `<=` `>` `>=`, `<<` `>>`, `+` `-`, `*` `/` `%`, unary `-` `+` `!` `~` `*` `&` `++` `--` `sizeof`, postfix `[i]` `++` `--`, calls, names, and number, character and string literals, of which those side by side are one. Values are 16-bit signed unless the type is `unsigned` or `long`.
- Macros and conditional directives are `cpp`'s ([below](#the-preprocessor)); `mcc` itself stops with `run cpp first` at a `#define`, an `#if`, an `#include "name"` or any other directive but `#include <name.h>`, `#line` and `#pragma`. `NULL` is 0. `#line N "file"` sets the file and line that errors report.
- `#include <name.h>` reads `/lib/mcc/name.h` and makes the output include `/lib/mcc/name.asm` once. The source and one header are open at once. `/* */` comments work; `//` does not.
- Anything else (`float`, `double`, `long long`) stops with `unsupported: name`.

## Operator rules

- `/` truncates toward zero and `%` takes the sign of the left operand. `/` and `%` by zero give 0; the program does not stop.
- `>>` is arithmetic. A shift by 16 or more gives 0 (`-1` when `>>` shifts a negative value).
- Comparisons are signed. `==`, `!=`, `<`, `<=`, `>`, `>=`, `!`, `&&` and `||` give 1 or 0, and any non-zero value is true.
- `&&`, `||` and `?:` do not evaluate the side they do not need. Arithmetic wraps to 16 bits.
- `examples/mcc/ops.c` and `branch.c` print one line for each rule above.

## Pointers, loops, and switch

- `*p` and `p[i]` load and store one byte through a `char*` and two through any other pointer. `&x` takes the address of a local, a parameter, `*p` or `p[i]`. A pointer to a local dangles once its function returns.
- `p + n`, `n + p` and `p - n` scale by the size of what `p` points to (1 for `char`, 2 otherwise); `p - q` gives the distance in those units. Pointer comparisons are unsigned. `void*` can be passed and compared but not dereferenced or scaled.
- The name of a function is a pointer to it, with or without `&`, and `p(1)` or `(*p)(1)` calls through one ([ADR 0162](adr/0162-function-pointers.md)). Arguments convert to the parameters in the type of `p`; behind `()` they are only promoted. In a program with [overlays](#overlays) the pointer leads to a stub in main memory, so it works from every segment.
- `sizeof` gives a constant (`char` 1, `int` and pointers 2, `long` 4, arrays and structs their full size); its operand is not evaluated. `++` and `--` step a pointer by the size of its target; a postfix form yields the old value.
- `break` leaves the nearest loop or `switch`; `continue` goes to the next test (the step of a `for`) of the nearest loop, even from inside a `switch`. A repeated `case`, a second `default`, and a `case` outside a `switch` are errors.
- `examples/mcc/loops.c`, `pointers.c` and `switch.c` print one line for each rule.

## Types and data

- Arithmetic converts to the common type: `char` to `int`, then `int` < `unsigned` < `long` < `unsigned long`. Unsigned `/`, `%`, `>>` and the compares are unsigned; a decimal literal from 32768 to 65535 is `unsigned`, and one that does not fit 16 bits is `long`. A cast to `char` keeps the low byte, and to `signed char` sign-extends it.
- An array decays to a pointer to its first element, so `a[i]`, `*(a + i)` and passing `a` to a function agree. `int a[] = {1, 2, 3}` and `char s[] = "hi"` take their length from the initializer. The braces of an inner array or struct may be left out.
- A `struct` or `union` has members at cumulative offsets (a union overlays them); `.` and `->` reach them, and `s = t` copies the bytes. A struct of up to 240 bytes goes to a function and comes back by value ([ADR 0174](adr/0174-frames-names-and-structs-by-value.md)); a pointer is faster.
- A global without an initializer is zero at every start. Initialized globals sit in the program. Globals together are limited to about 40,000 bytes; the parameters and small locals of a function to 250 bytes, and its arrays and structs of more than 64 bytes to 1,024 in all. All frames share 2,048 bytes, and nothing checks that, so a big array is better at file scope or `static`. The values of a local array or struct are constants, and are copied each time the declaration is reached.
- `case` labels, array lengths, enum values and global initializers may be constant expressions, with `sizeof`, enum names, casts, and the address of a fixed place such as a hardware register, `&*(unsigned char*)0x0900`. The initializer of a global pointer may also be a place in another global: `&a[2]`, `a + 2`, `&s.list[1]`. An initializer with bits that its type has no room for, as in `unsigned char c = 300`, is cut, and `mcc` prints a warning such as `prog.c:3: warning: 300 does not fit`; a cast says that it is meant.
- `examples/mcc/types.c`, `data.c`, `structs.c` and `goto.c` print one line for each rule.

## stdio

`#include <stdio.h>` gives `putchar(c)`, `puts(s)` and `printf(fmt, ...)` with `%d`, `%u`, `%x`, `%X`, `%s`, `%c` and `%%`, and `%ld`, `%lu`, `%lx` and `%lX` for a `long`, each with an optional `0` flag and field width (`%02X`, `%4d`). A `\n` prints as a new line. Console output goes through COUT, so redirection works.

It also gives file streams on the mounted root: `FILE`, `fopen` (`"r"`, `"w"`, `"a"`), `fclose`, `fread`, `fwrite`, `fgetc`, `getc`, `fgets`, `fputc`, `fputs`, `fprintf`, `sprintf`, `remove` and `rename`. Four streams may be open at once. `stdin` is one of them once it is used, and reads the keyboard, a pipe or a file, with a return as `\n`. `stdout` and `stderr` write to the screen at once, and `stderr` does so past a redirect. These three, `EOF` and `getc` are macros, so a program that uses them goes through `cpp`, as `cc` does by itself. `fclose` and `exit` write out what a stream holds, and so does the end of `main`.

`<string.h>` gives `strlen strcpy strncpy strcat strcmp strncmp strchr strrchr strstr strcspn memcpy memcmp memchr memset`, `<stdlib.h>` gives `exit`, `atoi`, `malloc`, `calloc` and `free` ([ADR 0166](adr/0166-a-heap-for-c.md)), and `<six.h>` gives the kernal: every `k_` and `mm_` function of [six-h.md](six-h.md) ([ADR 0123](adr/0123-mcc-kernal-bindings.md)). `<sixsys.h>` has only `mm_stash`, `mm_fetch`, `six_stat` and `six_queue`, and `<sixpage.h>` only the twelve that a large program with a hires page needs most, as a program can have 254 functions; include one of the three. `<tune.h>` plays music ([tune-h.md](tune-h.md)), and `<text.h>` writes fast text and panels on the hires pages ([text-h.md](text-h.md)). `<pics.h>` draws pictures at once ([pics-h.md](pics-h.md)), and `<shape.h>` polygons and strokes from tables ([shape-h.md](shape-h.md)). `main(int argc, char* argv[])` gets the command word and up to 126 arguments ([ADR 0128](adr/0128-shell-wildcards.md)).

`examples/mcc/macros.c`, `args.c`, `library.c` and `many.c` print one line for each rule.

## How the output works

The output starts with `.include "/lib/mcc/start.asm"`, which loads at `$0A00`, sets the soft stack, calls `F_main` and returns with RTS, and has these zero page names, all in `$C0`–`$CF`. `$60`–`$6F` holds the `register` variables. It ends with the libraries and `crt.asm`, the helpers. Of those the program gets only what it uses ([ADR 0164](adr/0164-programs-get-what-they-use.md)): `hello.c` is 638 bytes. The sources are in `examples/src/lib/`, with comments; `make tools` packs them into `lib/mcc/`.

| Name | Address | Use |
| --- | --- | --- |
| `MCSP` | `$C0`/`$C1` | Soft stack pointer, from `$D000` down |
| `MCFP` | `$C2`/`$C3` | Frame pointer |
| `MCAC` | `$C4`/`$C5` | The value of the last expression, and the return value |
| `MCT0`–`MCT6` | `$C6`–`$CE` | Temporaries |

`MCHI`, the high word of a `long`, is an ordinary variable in `crt.asm`, not zero page.

The caller pushes each argument as a 16-bit word (a `long` as four bytes), left to right, loads A with the total bytes of arguments, and JSRs `F_name`. A struct is pushed whole; one that a function returns is an address in `MCAC`, which may be below the stack already, so the caller copies it at once. A function saves `MCFP`, reserves its locals, and leaves with `JMP E_name`; the caller drops the arguments. The locals' size is the constant `FS_name`, defined after the body, so a local can be declared anywhere. An operator's left operand waits on the soft stack, unless the instructions can reach both operands where they are ([ADR 0203](adr/0203-faster-code-from-mini-c.md)): then a value may also wait in A, in A and X, or in the flags. A function with `register` variables saves the ones it uses in its frame when it starts (`MCSV1`–`MCSV8`), and restores them when it leaves (`MCRS1`–`MCRS8`). String literals are collected in aux bank 2 as they are read and written after the code as `S_<n>` labels. The compiler's name tables sit in aux bank 2 too. Banks 2 and 3 are the hires pages, so a picture left there is overwritten. The library keeps its pointers in zero page `$D0`–`$D7`.

## Building

`cc -o prog prog.c` runs `cpp`, `mcc` and `asm`, and shows how far each is: `2/3 mcc prog.c ....... 2083 lines`, with a dot for every 128 lines, or 1,024 for `asm`, which reads the program twice ([ADR 0175](adr/0175-progress-of-a-build.md)). `-q` shows only errors and warnings, `-u` skips what is up to date, and `-E` and `-S` stop after `cpp` and `mcc`.

## Warnings

`mcc` goes on after a warning, such as `prog.c:3: warning: 300 does not fit`. It warns of a constant that an initializer or `=` cuts, of `no return at the end of f` when a function that has a value can end without one, and of an `unused variable: n`. A cast says that a value is meant to be cut.

## What `-g` writes

`mcc -g` tells of the source in comments, so the program stays the same. `six -coverage` reads the lines ([ADR 0190](adr/0190-coverage-of-c-and-assembly.md)), and [the debugger](c.md#the-debugger) all of it ([ADR 0191](adr/0191-a-debugger-for-c.md)).

| Comment | What |
| --- | --- |
| `;@12 prog.c` | The code of line 12 follows; `;@0` ends the lines |
| `;@p slot name type n` | A parameter, `n` bytes above the small locals, which take `FS_function` bytes |
| `;@l slot name type n`, `;@b slot name type n` | A local, `n` bytes above `MCFP`, and a large one, `n` bytes below it |
| `;@r slot name type n`, `;@q slot name type n` | A `register` variable, and such a parameter, at the address `n` in zero page. A function that has any saves those of its caller as the last of its small locals, `RS_function` words |
| `;@v slot name type n` | A `static`, or an `extern` in a block |
| `;@g 0 name type 0` | A global, at `GV_name` |
| `;@e slot` | The variables from this slot on end |
| `;@s number tag bytes`, `;@m 0 name type offset` | A struct or union, with 0 bytes until it is defined, and its members |

A type is read from the left: `*` is a pointer to what follows, `[3]` an array, `f` a function that returns it, `{7}` the struct or union with that number, and `i`, `u`, `c`, `a`, `l`, `m`, `v` are `int`, `unsigned`, `char`, `signed char`, `long`, `unsigned long` and `void`. A block's struct may have the number of one in a block before.

## Limits

31 characters per name, 32 variables in view, 254 functions and 254 globals per program (`mcc` and `mcg65` are a program each) with those of the headers, 9 parameters, 160 types, 96 struct members, 64 enum constants, 32 typedef names, 8 nested loops, 4 nested switches with 32 case labels at once, and 8 KiB of string literals. At least eight parentheses, calls or statements can be inside one another; what is deeper than the stack allows stops with `nested too deeply`. There is no `float`, `long long`, bit-field or variadic macro. `asm` (below) is the native assembler.

## Fast code

`mcc` optimizes little, so in a loop that must keep up with the timer the source matters. These help most ([ADR 0203](adr/0203-faster-code-from-mini-c.md)):

- **`register`** for the counters and pointers of a loop. Eight `char`, `int`, `unsigned` or pointers at once are in zero page, and `++i`, `i < n`, `*p++`, `p->m` and `t[i]` of them take no call of a helper. `&` of any variable declared so is an error. Each costs its function about 50 cycles a call, so do not use it where there is no loop.
- **`unsigned char`** for what fits in a byte. Its sums, tests and `++` are done in place, and so is an element of a global array of at most 256 bytes with such an index.

| Cycles | Before ADR 0203 | Now | With `register` |
| --- | --- | --- | --- |
| Sieve of 1,024 flags | 1,798,846 | 1,798,846 | 279,799 |
| Quicksort of 100 words | 867,980 | 867,705 | 459,111 |
| CRC, bit by bit | 416,985 | 317,119 | 199,580 |
| Walks over strings | 128,055 | 122,407 | 15,515 |

These are from `examples/mcc/bench`; the ADR has all eight, with their sizes. [processors.md](processors.md) compares them with code by hand, and with the 65C02, 68000 and 68030.

An `int` local that is not `register` takes about 27 cycles to read, and a struct member through a local pointer about 60. Operators on constants cost nothing. `if (n)` is cheaper than `if (n != 0)`, which compares first. A division takes over 1,000 cycles, so take a remainder as `n - q * d` when the quotient is at hand. What has to be faster still can be [assembly](#assembly-of-your-own).

## Assembly of your own

What is still too slow in C can be a routine in an `.asm` file ([ADR 0177](adr/0177-assembly-and-interrupts-in-c-programs.md)). `#include "fast.asm"` adds the file to the program, and a prototype says how to call it:

```c
#include "fast.asm"
unsigned char least(unsigned char* list, unsigned char n);
```

```
F_least:
  LDY #0
  LDA (MCSP),Y          ; n, the last argument
  TAX
  LDY #2
  LDA (MCSP),Y          ; list, the one before
  STA $D8
  INY
  LDA (MCSP),Y
  STA $D9
  LDY #0
  LDA #$FF
least_next:
  CMP ($D8),Y
  BCC least_kept
  LDA ($D8),Y
least_kept:
  INY
  DEX
  BNE least_next
  STA MCAC
  LDA #0
  STA MCACH
  RTS
```

- A function `f` is the label `F_f`, and a global `g` is `GV_g`. For other names, do not start with `MC`, `KB`, `TN`, `TX`, `PC`, `SH`, `IRQ`, or one or two capitals and `_`: the compiler and the library have those.
- Each argument is a word on the soft stack, the last one at `(MCSP)`. The caller takes them off. The result goes to `MCAC` and `MCACH`; a `char` needs 0 in `MCACH`.
- `$D8`–`$FF` of the zero page is yours. `$C0`–`$D7` may be changed too, but for `MCSP` and `MCFP`, and so may A, X and Y. `$60`–`$6F` has the `register` variables of the caller, so leave it as it is.
- The name is taken from the file that has the `#include`, which may be a header. The code is always in main memory, also with overlays. A program can have four such files. They can use `.include`, but an edit of what that names does not build the program again.
- `#define` does not reach the file, so sizes and constants are repeated there.

`examples/lib/rails/search.asm` is the search of `rails` for the cheapest track. In C it took 2.2 million cycles, and here 260,000.

## Interrupts

`<irq.h>` has the interval timer call a C function, whatever the program does meanwhile:

```c
#include <irq.h>
static unsigned char ticks;
static void tick(void) { ++ticks; }
int main(void) { irq_every(17050, tick); /* ... */ irq_stop(); return 0; }
```

It adds about 800 cycles to each call. The function may use `int` and `char`, globals, and functions of the program that do the same. It must not use `long`, call through a pointer, or call the kernal or a library, but for `tune_tick`, and it must be in main memory, not in an overlay. Read a global of two bytes twice, or keep it to a `char`: a tick can fall between its bytes. The function has a page of its own at `$C800`, so the program's soft stack has 1,792 bytes then.

## Compiling itself

`mcc` compiles its own source, and the image in `examples/bin` is the result: built with itself it gives the same bytes ([ADR 0159](adr/0159-no-more-cc65.md)). `make tools` does it for `mcc`, `mcg65`, `cpp`, `asm`, `cc`, `run` and `make`. By hand, `cc -overlay -o /mcc2 bin/mcc.c` leaves an image, and the same with `mcg65`; compiled plainly each is too big for the 45,312 bytes a program can use. The first half takes 0.5 billion cycles in `cpp`, 0.7 billion in the compiler and 1.9 billion in `asm`, and the second 0.4, 0.6 and 1.5 billion.

## Conformance tests

`make c-testsuite` fetches [c-testsuite](https://github.com/c-testsuite/c-testsuite) (not committed) and runs each of its 174 C89 tests through `cpp` and `mcc`, runs them and compares their output. 149 pass; the other 25 are listed with a reason in `features/c-testsuite.skip`, which is the list of what C89 still needs ([ADR 0092](adr/0092-c-testsuite.md)).

## Overlays

A program that is too big for main memory is split into segments of up to 16 KB, a function at a time. They run from a window at `$7800`–`$B7FF`; a call into another segment goes through `MCFAR`, which loads the callee's segment and then the caller's again on return. There are two options, for `mcc` and for `cc`:

| Option | Where the segments wait | Use it when |
| --- | --- | --- |
| `-overlay` | The first six in aux banks 2 and 3, up to 26 more in the image file | The program does not draw in hires. A load from a bank is cheaper |
| `-paged` | All in the image file, up to 26 | The program draws in hires or keeps its own data in banks 2 and 3 |

Without either option, `#pragma paged` puts the functions after it in a new segment of the image file, and `#pragma resident` puts those after it in main memory ([ADR 0131](adr/0131-page-some-functions.md)). The first of the two has to come before the first function, so a program starts with `#pragma resident` and marks the parts it seldom needs. `examples/bin/xmas.c` pages its opening and its curtain that way, and its loop stays in memory.

A segment in the file costs about 2,600 cycles more to load than one in a bank, at 16 KB; `mcc` as one program took 6.0 million cycles for `hello.c` with `-overlay`, as it was built, and about twice that with `-paged` ([ADR 0130](adr/0130-segments-in-the-image-file.md)). Segments are filled in source order, so keep functions that call each other in a loop next to each other, and put the busiest first for `-overlay`.

A program with segments in the file opens its own image when it starts and keeps it open, so it has three file handles left, not four. Loading a segment stores that handle in the file port's handle register: a program that drives the port itself has to store its own handle again after a call that may be paged. It ends with `mcc: cannot read the program's segments` and status 1 when the image cannot be read, for example after it closes every handle through the file port, or when it is started from the monitor and `IOBUF` no longer has its path. The library, the strings and all file-scope data, constant tables too, stay in main memory and must end below `$7800`; a large table can be read from a data file with the file port's seek command.

 `-segsize bytes` sets where a segment closes. A function larger than the window stops with `function too large for an overlay`. Generated code also uses fused helpers (`MCPK`, `MCLVW`, `MCADDC`, `MCPLW` and others) for what most statements do, which keeps the output small. `mcc` itself runs this way ([ADR 0091](adr/0091-mini-c-overlays.md)). A call to another segment keeps its return address in page `$0300`, so it takes no more of the 6502's stack than a plain one. There is room for 85 of them inside one another; one more ends the program with `mcc: too many calls between segments` and status 1.

## The assembler

`asm file.asm` assembles a source into the load image `file` (the origin as two bytes, then the bytes), written through `file.tmp` and a rename so a failed run leaves the old image alone. It takes the host assembler's syntax: every mnemonic and mode, labels, `name = value` (any name but an instruction's), `* =` and `.org`, `.byte`, `.text`, `<`, `>` and `+offset`, `.macro`, and `.include` (relative to the including file, or from the root when the path starts with `/`). Errors print as `file:line: message`. A source with `.overlay` sections becomes an extended image that holds the segments ([ADR 0125](adr/0125-mini-c-builds-everything.md)). `GO` is refused with `unsupported:`, and a value that does not fit a byte, or a write below an address already written, is an error where the host would quietly truncate or overwrite. A gap after `.org` is filled with zeros.

`/bin/name` is run before `/bin/name.asm`, so `asm bin/echo.asm` makes `echo` run from the image ([ADR 0096](adr/0096-native-assembler.md)).
