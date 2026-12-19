# mini-c Specification

## Purpose

A C compiler that runs on the 6502 inside the machine and writes 6502 assembly, growing toward one that can compile its own source and replace cc65.

## Requirements

### Requirement: mcc writes assembly beside the source
`mcc path.c`, run from the shell, MUST compile the mini-C file at `path.c` and write the assembly to the same path with `.c` replaced by `.asm`, replacing any file there. It MUST print nothing on success. With no argument, or with a path that does not end in `.c`, it MUST print a usage line and write nothing.

#### Scenario: Compile hello
- **GIVEN** a root with `/bin/mcc` and `/lib/mcc/`
- **AND** `hello.c` that includes `<stdio.h>` and calls `printf("hello, world\n")`
- **WHEN** the operator enters `mcc hello.c`
- **THEN** `hello.asm` exists beside `hello.c`

#### Scenario: No argument
- **WHEN** the operator enters `mcc`
- **THEN** a line starting `usage: mcc` appears

### Requirement: The output runs without a link step
The written `.asm` MUST assemble and run with the shell's `./file.asm`. It MUST call `main` and return to the shell when `main` returns. Library code MUST come in with `.include`.

#### Scenario: Hello runs
- **GIVEN** `mcc hello.c` succeeded
- **WHEN** the operator enters `./hello.asm`
- **THEN** the screen shows `hello, world`
- **AND** the shell prompt follows

### Requirement: Angle-bracket headers come from /lib/mcc
`#include <name.h>` MUST read `/lib/mcc/name.h` and MUST make the output include `/lib/mcc/name.asm` once, however often the header is included. `#include "name.h"` MUST read `name.h` from the source's directory. A header that cannot be opened MUST be an error.

#### Scenario: Missing header
- **GIVEN** `bad.c` includes `<nosuch.h>`
- **WHEN** the operator enters `mcc bad.c`
- **THEN** `bad.c:1: cannot open <nosuch.h>` appears

### Requirement: stdio prints to the console
`<stdio.h>` MUST declare `putchar(c)`, `puts(s)` and `printf(fmt, ...)`. They MUST write through COUT, so `>` redirection applies. `puts` MUST add a new line. `printf` MUST support `%d` (signed 16-bit), `%s`, `%c` and `%%`.

#### Scenario: printf conversions
- **GIVEN** a program that runs `printf("%d %s%c %%\n", -12, "ab", 'c')`
- **WHEN** it is compiled with mcc and run
- **THEN** the screen shows `-12 abc %`

### Requirement: The mini-C subset
mcc MUST accept function definitions and prototypes with parameters, `int` (16-bit signed), `char` (8-bit unsigned) and pointers to them, `void` returns, local variables, the expressions, operators and statements defined in the requirements below, calls, `return`, and decimal, character and string literals with `\n`, `\t`, `\\`, `\'`, `\"` and `\0`. Parameters and locals MUST be private to each call, so a function can call itself.

#### Scenario: Locals and arithmetic
- **GIVEN** a function `int add(int a, int b) { int s; s = a + b; return s; }`
- **WHEN** `main` prints `add(40, 2) - 1` with `%d`
- **THEN** the screen shows `41`

#### Scenario: Nested calls keep their arguments
- **GIVEN** the function `add` above
- **WHEN** `main` prints `add(add(1, 2), add(3, 4))` with `%d`
- **THEN** the screen shows `10`

### Requirement: Errors name the line and write nothing
Source that is not in the subset, an undeclared name, or a call to an undeclared function MUST make mcc print `path:line: message` for the first error and stop. It MUST NOT write or change the `.asm` file, and MUST NOT leave its temporary file `path.asm.tmp` behind.

#### Scenario: Unsupported statement
- **GIVEN** `loop.c` whose line 3 is `goto done;`
- **AND** an older `loop.asm` beside it
- **WHEN** the operator enters `mcc loop.c`
- **THEN** a line starting `loop.c:3:` appears
- **AND** `loop.asm` is unchanged
- **AND** there is no `loop.asm.tmp`

### Requirement: Generated programs keep to the C memory map
A generated program MUST load at `$0800`. Its runtime MUST use only zero page `$C0`–`$FF` and a stack below `$D000`, as cc65 programs do (ADR 0071), and MUST NOT write the OS slots `$A0`–`$AF` except through syscalls.

#### Scenario: Shell state survives a program
- **GIVEN** a compiled hello
- **WHEN** it runs twice in a row
- **THEN** both runs print `hello, world` and the prompt shows the same directory

### Requirement: Arithmetic and bitwise operators
mcc MUST accept `*`, `/`, `%`, `+`, `-`, `<<`, `>>`, `&`, `^`, `|`, unary `+`, `-` and `~`, with C's precedence and left-to-right grouping, and parentheses. Arithmetic MUST wrap to 16 bits. `/` MUST truncate toward zero and `%` MUST take the sign of the left operand. `/` and `%` by zero MUST give `0` and not stop the program. `>>` MUST be arithmetic, and a shift by 16 or more MUST give `0` (`-1` for `>>` of a negative value).

#### Scenario: Precedence
- **WHEN** `main` prints `2 + 3 * 4` and `(2 + 3) * 4` with `%d`
- **THEN** the screen shows `14` and `20`

#### Scenario: Signed division and remainder
- **WHEN** `main` prints `-7 / 2` and `-7 % 3` with `%d`
- **THEN** the screen shows `-3` and `-1`

#### Scenario: Shifts and bit operators
- **WHEN** `main` prints `1 << 4`, `-16 >> 2`, `15 ^ 60`, `~5` and `6 & 3 | 8` with `%d`
- **THEN** the screen shows `16`, `-4`, `51`, `-6` and `10`

#### Scenario: Division by zero
- **WHEN** `main` prints `5 / 0` and `5 % 0` with `%d`
- **THEN** the screen shows `0` and `0`

### Requirement: Comparison and logical operators
mcc MUST accept `==`, `!=`, `<`, `<=`, `>`, `>=` (signed), `!`, `&&` and `||`. Each MUST yield `1` for true and `0` for false, and any non-zero value MUST count as true. `&&` and `||` MUST NOT evaluate their right operand when the left one decides the result.

#### Scenario: Comparisons are signed
- **WHEN** `main` prints `-1 < 1`, `3 >= 3` and `2 != 2` with `%d`
- **THEN** the screen shows `1`, `1` and `0`

#### Scenario: Logical results are 0 or 1
- **WHEN** `main` prints `!7`, `!0`, `5 && 9` and `0 || 4` with `%d`
- **THEN** the screen shows `0`, `1`, `1` and `1`

#### Scenario: The right side is skipped
- **GIVEN** a function `int hit(void)` that prints `H` and returns `1`
- **WHEN** `main` evaluates `0 && hit()` and `1 || hit()`
- **THEN** the screen shows no `H`

### Requirement: The conditional expression
mcc MUST accept `a ? b : c`. It MUST evaluate `a`, then only the branch it selects, and may nest on its right (`a ? b : c ? d : e`).

#### Scenario: One branch runs
- **WHEN** `main` prints `1 ? 10 : 20` and `0 ? 10 : 20` with `%d`
- **THEN** the screen shows `10` and `20`

#### Scenario: The unchosen branch has no effect
- **GIVEN** `hit` above
- **WHEN** `main` evaluates `1 ? 0 : hit()`
- **THEN** the screen shows no `H`

### Requirement: The if statement
mcc MUST accept `if (e) s` and `if (e) s else s`, where each `s` is a statement or a block, and `else if` chains. An `else` MUST belong to the nearest `if` that has none. A function with an `if` MUST be able to `return` from inside it.

#### Scenario: Choosing a branch
- **GIVEN** `int max(int a, int b) { if (a > b) return a; else return b; }`
- **WHEN** `main` prints `max(3, 9)` and `max(7, -2)` with `%d`
- **THEN** the screen shows `9` and `7`

#### Scenario: else if chain
- **GIVEN** a function that returns `-1` for a negative argument, `0` for zero and `1` otherwise, with `if`, `else if` and `else`
- **WHEN** `main` prints its results for `-5`, `0` and `8`
- **THEN** the screen shows `-1`, `0` and `1`

#### Scenario: Nearest if gets the else
- **GIVEN** `if (a) if (b) puts("x"); else puts("y");` with `a` true and `b` false
- **WHEN** it runs
- **THEN** the screen shows `y`

### Requirement: Assignment operators and increment
mcc MUST accept `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=` and `>>=`, which group right to left and yield the stored value, and prefix and postfix `++` and `--`. A prefix form yields the new value and a postfix form the old one. The target MUST be a variable, `*e` or `e[i]`; any other target is an error. A `char` target keeps its low byte.

#### Scenario: Compound assignment
- **GIVEN** `int x; x = 10; x += 5; x -= 3; x *= 4; x /= 3; x %= 7; x <<= 3; x >>= 1; x |= 1; x &= 13; x ^= 6;`
- **WHEN** `main` prints `x` with `%d`
- **THEN** the screen shows `15`

#### Scenario: Chained assignment
- **WHEN** `main` runs `a = b = 3` and prints `a + b` with `%d`
- **THEN** the screen shows `6`

#### Scenario: Prefix and postfix
- **GIVEN** `int i; i = 5;`
- **WHEN** `main` prints `i++`, `++i`, `i--` and `--i`, then `i`, with `%d`
- **THEN** the screen shows `5`, `7`, `7`, `5`, then `5`

#### Scenario: A char wraps
- **GIVEN** `char c; c = 255;`
- **WHEN** `main` runs `c++` and prints `c`
- **THEN** the screen shows `0`

#### Scenario: Bad target
- **GIVEN** a source containing `3 = x;`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: invalid assignment`

### Requirement: The comma operator
mcc MUST accept `a, b`, which evaluates `a`, then `b`, and yields `b`. A comma MUST separate call arguments, not form one, so `f(a, b)` has two arguments and `f((a, b))` has one.

#### Scenario: Comma yields the last value
- **WHEN** `main` prints `(a = 1, b = 2, a + b)` with `%d`
- **THEN** the screen shows `3`

### Requirement: Pointer operators
mcc MUST accept unary `*` (dereference), unary `&` (the address of a local, a parameter, `*e` or `e[i]`) and indexing `p[i]`, which means `*(p + i)`. Dereferencing and indexing MUST load and store one byte through a `char*` and two through any other pointer. `*e`, `e[i]` and `&` of one of them MUST be accepted as assignment targets and operands where C allows it. `void*` MAY be passed, assigned and compared, but MUST NOT be dereferenced or scaled.

#### Scenario: Swap through pointers
- **GIVEN** `void swap(int* a, int* b) { int t; t = *a; *a = *b; *b = t; }`
- **WHEN** `main` calls `swap(&x, &y)` with `x` 1 and `y` 2 and prints both with `%d`
- **THEN** the screen shows `2` and `1`

#### Scenario: Indexing a string
- **WHEN** `main` prints `"hello"[1]` and `s[4]` with `%c`, where `s` is `char* s = "hello"`
- **THEN** the screen shows `e` and `o`

#### Scenario: Walk a string
- **GIVEN** `char* s = "abc"; int n; n = 0; while (*s++) n++;`
- **WHEN** `main` prints `n`
- **THEN** the screen shows `3`

#### Scenario: Bad dereference
- **GIVEN** a source containing `*3` or `*v` where `v` is an `int`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: not a pointer`

### Requirement: Pointer arithmetic and comparison
mcc MUST accept `p + n`, `n + p`, `p - n` and `p - q`. Adding to or subtracting from a pointer MUST scale by the size of what it points to (`char` 1, `int` and pointers 2), and `p - q` MUST give the distance in those units. Comparing pointers MUST be unsigned.

#### Scenario: Pointer arithmetic scales
- **GIVEN** `int v; int* a; int* b; a = &v; b = a + 3;`
- **WHEN** `main` prints `b - a` with `%d`
- **THEN** the screen shows `3`

#### Scenario: A char pointer steps by one byte
- **GIVEN** `char* s = "abc"; char* t; t = s + 2;`
- **WHEN** `main` prints `t - s` and `*t` with `%d` and `%c`
- **THEN** the screen shows `2` and `c`

#### Scenario: Pointers to locals compare unsigned
- **GIVEN** two locals `a` and `b` and `char* p = &a;`
- **WHEN** `main` prints `p == &a` and `p != &b` with `%d`
- **THEN** the screen shows `1` and `1`

### Requirement: sizeof
mcc MUST accept `sizeof(type)` and `sizeof e` as an integer constant: `char` is 1, `int` and every pointer 2. The operand expression MUST NOT be evaluated.

#### Scenario: Sizes
- **WHEN** `main` prints `sizeof(int)`, `sizeof(char)`, `sizeof(char*)` and `sizeof x` for `int x` with `%d`
- **THEN** the screen shows `2`, `1`, `2` and `2`

#### Scenario: The operand has no effect
- **GIVEN** `int n; n = 4;`
- **WHEN** `main` evaluates `sizeof(n++)` and prints `n`
- **THEN** the screen shows `4`

### Requirement: Declarations and scope
mcc MUST accept a local declaration wherever a statement may begin: in any block and in a `for` header. A declaration MAY declare several names, each with its own `*`s, and MAY give each an initializer, as in `int a = 1, *b = &a;`. A name MUST be visible from its declaration to the end of its block, MAY hide an outer name, and MUST NOT be declared twice in one block. Using a name after its block ends MUST be an error.

#### Scenario: Shadowing
- **GIVEN** `int x = 1; { int x = 2; printf("%d", x); } printf("%d", x);`
- **WHEN** it runs
- **THEN** the screen shows `2` then `1`

#### Scenario: Declaration after a statement
- **GIVEN** a function that prints a parameter and then declares `int t = 5;` and prints `t`
- **WHEN** it runs
- **THEN** both values print correctly

#### Scenario: Name out of scope
- **GIVEN** `{ int y; } y = 1;`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: undeclared: y`

### Requirement: Loops
mcc MUST accept `while (e) s`, `do s while (e);` and `for (init; test; step) s`, where each clause of the `for` MAY be empty (an empty test is true) and `init` MAY be a declaration whose names end with the loop. `break` MUST leave the nearest loop or `switch`, and `continue` MUST go to the next test of the nearest loop (the step of a `for`). Either outside what it needs MUST be an error.

#### Scenario: while
- **GIVEN** `int i = 0; int s = 0; while (i < 5) { s += i; i++; }`
- **WHEN** `main` prints `s`
- **THEN** the screen shows `10`

#### Scenario: do while runs once
- **GIVEN** `int n = 9; do { n++; } while (n < 3);`
- **WHEN** `main` prints `n`
- **THEN** the screen shows `10`

#### Scenario: for with a declaration
- **GIVEN** `int s = 0; for (int i = 1; i <= 4; i++) s += i * i;`
- **WHEN** `main` prints `s`
- **THEN** the screen shows `30`

#### Scenario: break and continue
- **GIVEN** a `for` over `0..9` that skips the odd values with `continue` and stops at 6 with `break`, printing each value it keeps
- **WHEN** it runs
- **THEN** the screen shows `0`, `2` and `4`

#### Scenario: Stray break
- **GIVEN** a `break;` outside any loop or `switch`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: break outside a loop or switch`

### Requirement: switch
mcc MUST accept `switch (e) { ... }` with `case c:` labels, where `c` is an integer or character literal with an optional leading `-`, and one optional `default:`. Control MUST go to the matching `case`, else to `default`, else past the `switch`, and MUST fall through into the next label unless a `break` or `return` stops it. A repeated case value, a second `default`, and a `case` or `default` outside a `switch` MUST be errors. A `continue` inside a `switch` MUST act on the enclosing loop.

#### Scenario: Matching and default
- **GIVEN** a function that switches on its argument: `case 1:` returns 10, `case 2:` returns 20, `default:` returns 0
- **WHEN** `main` prints its results for `1`, `2` and `9`
- **THEN** the screen shows `10`, `20` and `0`

#### Scenario: Fall through and break
- **GIVEN** `switch (n) { case 1: s += 1; case 2: s += 2; break; case 3: s += 4; }` with `s` reset to 0 before each run
- **WHEN** it runs for `n` 1, 2 and 3 in turn
- **THEN** `s` is 3, 2 and 4 after the three runs

#### Scenario: Negative and character cases
- **GIVEN** `switch (c) { case 'a': ...; case -1: ...; }`
- **WHEN** it runs for `'a'` and `-1`
- **THEN** each reaches its own case

#### Scenario: continue inside a switch
- **GIVEN** a `for` loop whose body is a `switch` with `case 2: continue;`
- **WHEN** it runs
- **THEN** the loop goes on with its next step and the program does not lose or change its stack

#### Scenario: Duplicate case
- **GIVEN** a `switch` with two `case 1:` labels
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: duplicate case`
