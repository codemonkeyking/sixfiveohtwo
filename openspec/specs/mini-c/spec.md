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
`#include <name.h>` MUST read `/lib/mcc/name.h` and MUST make the output include `/lib/mcc/name.asm` once, however often the header is included. A header that cannot be opened MUST be an error. `#include "name.h"` MUST be an error that says to run `cpp` first.

#### Scenario: Missing header
- **GIVEN** `bad.c` includes `<nosuch.h>`
- **WHEN** the operator enters `mcc bad.c`
- **THEN** `bad.c:1: cannot open <nosuch.h>` appears

#### Scenario: A quoted include needs cpp
- **GIVEN** `bad.c` includes `"x.h"`
- **WHEN** the operator enters `mcc bad.c`
- **THEN** `bad.c:1: run cpp first` appears

### Requirement: stdio prints to the console
`<stdio.h>` MUST declare `putchar(c)`, `puts(s)` and `printf(fmt, ...)`. They MUST write through COUT, so `>` redirection applies. `puts` MUST add a new line. `printf` MUST support `%d` (signed 16-bit), `%s`, `%c` and `%%`.

#### Scenario: printf conversions
- **GIVEN** a program that runs `printf("%d %s%c %%\n", -12, "ab", 'c')`
- **WHEN** it is compiled with mcc and run
- **THEN** the screen shows `-12 abc %`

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

### Requirement: Errors name the line and write nothing
Source that is not in the subset, an undeclared name, or a call to an undeclared function MUST make mcc print `path:line: message` for the first error and stop. It MUST NOT write or change the `.asm` file, and MUST NOT leave its temporary file `path.asm.tmp` behind.

#### Scenario: Unsupported statement
- **GIVEN** `loop.c` whose line 3 is `double d;`
- **AND** an older `loop.asm` beside it
- **WHEN** the operator enters `mcc loop.c`
- **THEN** a line starting `loop.c:3:` appears
- **AND** `loop.asm` is unchanged
- **AND** there is no `loop.asm.tmp`

### Requirement: Generated programs keep to the C memory map
A generated program MUST load at `$0A00`. Its runtime MUST use only zero page `$C0`–`$FF`, `$60`–`$6F` for `register` variables, and a stack below `$D000` (ADR 0071, 0203), and MUST NOT write the OS slots `$A0`–`$AF` except through syscalls and for the exit status.

#### Scenario: Shell state survives a program
- **GIVEN** a compiled hello
- **WHEN** it runs twice in a row
- **THEN** both runs print `hello, world` and the prompt shows the same directory

#### Scenario: Zero page of the output
- **WHEN** a program without `register` variables is compiled
- **THEN** its own code writes no zero page below `$C0`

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
mcc MUST accept `p + n`, `n + p`, `p - n` and `p - q`. Adding to or subtracting from a pointer MUST scale by the size of what it points to, and `p - q` MUST give the distance in those units. Comparing pointers MUST be unsigned.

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
mcc MUST accept `sizeof(type)` and `sizeof e` as an integer constant of the size in bytes: `char` and `signed char` 1, `int`, `short`, `unsigned` and every pointer 2, `long` 4, an array its elements' total, and a struct or union its members' total. The operand expression MUST NOT be evaluated.

#### Scenario: Sizes
- **WHEN** `main` prints `sizeof(int)`, `sizeof(char)`, `sizeof(char*)`, `sizeof x` for `int x`, `sizeof(long)` and `sizeof a` for `int a[5]` with `%d`
- **THEN** the screen shows `2`, `1`, `2`, `2`, `4` and `10`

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
mcc MUST accept `switch (e) { ... }` with `case c:` labels, where `c` is a constant expression, and one optional `default:`. Control MUST go to the matching `case`, else to `default`, else past the `switch`, and MUST fall through into the next label unless a `break` or `return` stops it. A repeated case value, a second `default`, and a `case` or `default` outside a `switch` MUST be errors. A `continue` inside a `switch` MUST act on the enclosing loop.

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

#### Scenario: Computed cases
- **GIVEN** `enum { TWO = 2 }` and `switch (c) { case TWO * 3: ...; }`
- **WHEN** it runs for `6`
- **THEN** it reaches that case

#### Scenario: continue inside a switch
- **GIVEN** a `for` loop whose body is a `switch` with `case 2: continue;`
- **WHEN** it runs
- **THEN** the loop goes on with its next step and the program does not lose or change its stack

#### Scenario: Duplicate case
- **GIVEN** a `switch` with two `case 1:` labels
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: duplicate case`

### Requirement: Integer types
mcc MUST accept `char` (8-bit unsigned), `signed char`, `short` and `int` (16-bit signed), `unsigned` (16-bit), `long` (32-bit signed) and `unsigned long`, with `signed` alone meaning `int`. A `char` or `signed char` MUST widen to `int`, and a mixed operation MUST convert both sides to the higher of `int`, `unsigned`, `long`, `unsigned long`. Division, remainder, right shift and the ordering comparisons MUST be unsigned when the converted type is unsigned. `long long` MUST be an error.

#### Scenario: Unsigned arithmetic
- **GIVEN** `unsigned u = 65535;`
- **WHEN** `main` prints `u / 2`, `u > 1`, `u >> 15` and `(int)u` with `%u`, `%d`, `%u` and `%d`
- **THEN** the screen shows `32767`, `1`, `1` and `-1`

#### Scenario: Signed char sign-extends
- **GIVEN** `signed char c = 200; char d = 200;`
- **WHEN** `main` prints `c` and `d` with `%d`
- **THEN** the screen shows `-56` and `200`

#### Scenario: long reaches past 16 bits
- **GIVEN** `long a = 100000; long b = 3;`
- **WHEN** `main` prints `a * b`, `a / b`, `a % b`, `a - 200000` and `a > 99999` with `%ld`, `%ld`, `%ld`, `%ld` and `%d`
- **THEN** the screen shows `300000`, `33333`, `1`, `-100000` and `1`

#### Scenario: Mixed types convert
- **GIVEN** `long a = 70000; int i = -1; unsigned u = 1;`
- **WHEN** `main` prints `a + i` with `%ld` and `u + i` with `%u`
- **THEN** the screen shows `69999` and `0`

#### Scenario: printf prints the wider types
- **GIVEN** `unsigned u = 65535; long a = 100000;`
- **WHEN** `main` prints `u` with `%u` and `%x`, and `a` with `%ld` and `%lx`
- **THEN** the screen shows `65535`, `ffff`, `100000` and `186a0`

#### Scenario: long long is rejected
- **GIVEN** a source containing `long long x;`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: unsupported: long long`

### Requirement: printf prints the wider types
`printf` MUST accept `%u`, `%x`, `%X`, `%ld`, `%lu`, `%lx` and `%lX` beside `%d`, `%s`, `%c` and `%%`, taking two bytes for the short conversions and four for the long ones. A decimal field width MUST pad on the left with spaces, or with zeros after a `0` flag, and MUST NOT cut a longer value.

#### Scenario: Hexadecimal and long
- **WHEN** `main` prints `255` with `%x` and `70000` as a `long` with `%lu`
- **THEN** the screen shows `ff` and `70000`

#### Scenario: Widths and upper case
- **WHEN** `main` prints `10`, `10`, `300` and `-5` with `%02X`, `%04X`, `%2d` and `%4d`
- **THEN** the screen shows `0A`, `000A`, `300` and `  -5`

### Requirement: Arrays
mcc MUST accept `T name[N]` with a constant `N`, `T name[]` when an initializer gives the length, and arrays of arrays. An array name in an expression MUST become a pointer to its first element, except as the operand of `sizeof` or `&`. `a[i]` MUST index it. An array parameter MUST be a pointer. The parameters and the small locals of a function MAY take 250 bytes, and its arrays and structs of more than 64 bytes 1,024 in all; more MUST be an error that names the limit.

#### Scenario: Fill and sum
- **GIVEN** `int a[5]; int s = 0; for (int i = 0; i < 5; i++) a[i] = i * i; for (int i = 0; i < 5; i++) s += a[i];`
- **WHEN** `main` prints `s` with `%d`
- **THEN** the screen shows `30`

#### Scenario: Two dimensions
- **GIVEN** `int m[2][3];` filled so `m[i][j]` is `10 * i + j`
- **WHEN** `main` prints `m[1][2]` and `sizeof m` with `%d`
- **THEN** the screen shows `12` and `12`

#### Scenario: Array length from the initializer
- **GIVEN** `char s[] = "hey"; int n[] = {4, 5, 6, 7};`
- **WHEN** `main` prints `sizeof s`, `sizeof n` and `n[3]` with `%d`
- **THEN** the screen shows `4`, `8` and `7`

#### Scenario: An array passes as a pointer
- **GIVEN** `int total(int* p, int n)` summing `p[0..n-1]` and `int a[3] = {1, 2, 3};`
- **WHEN** `main` prints `total(a, 3)` with `%d`
- **THEN** the screen shows `6`

#### Scenario: A large local
- **GIVEN** a recursive function with `int a[200];` and `char c[300];`
- **WHEN** it is compiled and run
- **THEN** each call has arrays of its own

#### Scenario: A frame that is too large
- **GIVEN** a function with `int big[600];`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: too many variables for one function`

### Requirement: Globals and initializers
mcc MUST accept variables and arrays at file scope. A global without an initializer MUST be zero when the program starts, on every run. An initializer MUST be a constant expression, a string literal, the address of a global, array or function, or a brace list of these, nested to match an array or struct; a local MAY also use any expression for a scalar. `static` and `extern` MUST be accepted at file scope, and an `extern` name that is used MUST be defined before the file ends.

#### Scenario: Zeroed and initialized globals
- **GIVEN** `int count; int limit = 7; char name[] = "go"; int primes[] = {2, 3, 5};`
- **WHEN** `main` prints `count`, `limit`, `name` and `primes[2]` with `%d`, `%d`, `%s` and `%d`
- **THEN** the screen shows `0`, `7`, `go` and `5`

#### Scenario: A global survives between calls and between runs
- **GIVEN** a function that does `count++` on a global and `main` that calls it twice and prints `count`
- **WHEN** the program is run twice from the shell
- **THEN** both runs show `2`

#### Scenario: A static local persists
- **GIVEN** `int next(void) { static int n = 10; return n++; }`
- **WHEN** `main` prints `next()`, `next()` with `%d`
- **THEN** the screen shows `10` and `11`

#### Scenario: A pointer initialized with an address
- **GIVEN** `int v = 9; int* p = &v; char* s = "hi";`
- **WHEN** `main` prints `*p` and `s` with `%d` and `%s`
- **THEN** the screen shows `9` and `hi`

#### Scenario: A global that is too large
- **GIVEN** `char huge[60000];`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: program too large`

#### Scenario: extern without a definition
- **GIVEN** `extern int missing;` and a use of `missing`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: undefined: missing`

### Requirement: struct and union
mcc MUST accept `struct` and `union` with a tag, members of any type including other aggregates and arrays, and instances at file or function scope. `s.m` and `p->m` MUST reach a member as an lvalue. A struct MUST lay its members out in order with no padding, and a union MUST overlay them. A struct MAY be assigned to another of the same type, and be initialized with a brace list. A struct or union of up to 240 bytes MUST go to a function and come back by value.

#### Scenario: Members and sizes
- **GIVEN** `struct pt { int x; char c; int y; };` and `struct pt p;` with `p.x = 3; p.c = 'k'; p.y = 5;`
- **WHEN** `main` prints `p.x + p.y`, `p.c` and `sizeof p` with `%d`, `%c` and `%d`
- **THEN** the screen shows `8`, `k` and `5`

#### Scenario: Through a pointer
- **GIVEN** `void bump(struct pt* q) { q->x += 10; }` and `p.x` 3
- **WHEN** `main` calls `bump(&p)` and prints `p.x` with `%d`
- **THEN** the screen shows `13`

#### Scenario: Union overlays
- **GIVEN** `union u { int w; char b[2]; } v;` with `v.w = 0x0102;`
- **WHEN** `main` prints `v.b[0]`, `v.b[1]` and `sizeof v` with `%d`
- **THEN** the screen shows `2`, `1` and `2`

#### Scenario: Assignment and initializers
- **GIVEN** `struct pt a = {1, 'z', 2}; struct pt b; b = a;`
- **WHEN** `main` prints `b.x`, `b.c` and `b.y` with `%d`, `%c` and `%d`
- **THEN** the screen shows `1`, `z` and `2`

#### Scenario: A list node
- **GIVEN** `struct node { int v; struct node* next; };` with two linked nodes
- **WHEN** `main` walks the list from the head summing `v`
- **THEN** the sum is correct

#### Scenario: By value
- **GIVEN** `struct pt turned(struct pt p)`, which changes `p` and returns it
- **WHEN** `main` runs `b = turned(a);` and prints `turned(b).x`
- **THEN** `a` is as it was, and `b` and the member are right

#### Scenario: By value is rejected
- **GIVEN** a function taking a `struct pt` parameter
- **WHEN** it is called with an `int` or a struct of another type
- **THEN** `mcc` prints `file.c:line: incompatible types`

### Requirement: enum, typedef, and casts
mcc MUST accept `enum` with optional tag and values (each constant is the previous plus one, or a constant expression), `typedef` of any type, and the cast `(type)e` where `type` is any type or typedef name. An enum constant MUST be usable wherever a constant expression is, and a cast MUST convert the value as the target type requires and be valid for pointers.

#### Scenario: Enum values
- **GIVEN** `enum color { RED, GREEN = 5, BLUE };`
- **WHEN** `main` prints `RED`, `GREEN` and `BLUE` with `%d`
- **THEN** the screen shows `0`, `5` and `6`

#### Scenario: typedef
- **GIVEN** `typedef struct pt Point; typedef unsigned word;` and `Point p; word w = 65535;`
- **WHEN** `main` uses them
- **THEN** they behave as the underlying types

#### Scenario: Casts narrow and widen
- **WHEN** `main` prints `(char)300`, `(int)(char)200`, `(long)-1 > 0` and `(unsigned)-1` with `%d`, `%d`, `%d` and `%u`
- **THEN** the screen shows `44`, `200`, `0` and `65535`

#### Scenario: A cast on a pointer
- **GIVEN** `int v = 0x0102; char* b = (char*)&v;`
- **WHEN** `main` prints `b[0]` with `%d`
- **THEN** the screen shows `2`

### Requirement: Constant expressions
mcc MUST evaluate a constant expression, over 32-bit integers, for array lengths, enum values, `case` labels and initializers of globals. It MUST accept literals, enum names, `sizeof`, unary `-`, `~`, `!`, the binary operators, comparisons, `&&`, `||`, `?:`, parentheses, casts, and `&*(type*)n`, the address of a fixed place in memory. A non-constant where one is needed MUST be an error.

#### Scenario: Computed sizes and values
- **GIVEN** `enum { N = 2 + 3 }; int a[N * 2]; int w = sizeof(a) / 2 + (1 << 4);`
- **WHEN** `main` prints `sizeof a` and `w` with `%d`
- **THEN** the screen shows `20` and `26`

#### Scenario: The address of a register
- **GIVEN** `unsigned char* const reg[1] = { &(*(volatile unsigned char*)0x0900) };`
- **WHEN** `main` prints `(unsigned)reg[0]` with `%x`
- **THEN** the screen shows `900`

#### Scenario: A variable is not constant
- **GIVEN** `int n = 3; int a[n];`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: not a constant`

### Requirement: Storage-class and qualifier keywords, and goto
mcc MUST accept `const`, `volatile` and `auto` and ignore them, MUST accept `register`, and MUST accept `goto name;` and `name:` labels within a function. A label MUST be visible in the whole function it is in, a `goto` to a label never defined MUST be an error when the function ends, and a label defined twice MUST be an error.

#### Scenario: Qualifiers are ignored
- **GIVEN** `const int k = 4; volatile int v = 2; register int r = k + v;`
- **WHEN** `main` prints `r` with `%d`
- **THEN** the screen shows `6`

#### Scenario: goto forward and back
- **GIVEN** a function that counts to 3 with a `goto` back to a label, then jumps forward past a `puts("skipped")`
- **WHEN** it runs
- **THEN** the count is 3 and `skipped` does not print

#### Scenario: A label that is never defined
- **GIVEN** a function with `goto nowhere;`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:line: undefined label: nowhere`

### Requirement: Integer literal types follow C89
A decimal literal without a suffix MUST be `int` when it fits, else `long`, else `unsigned long`. An octal or hexadecimal literal MUST be the first of `int`, `unsigned`, `long`, `unsigned long` that holds it. A `u` or `l` suffix MUST select the first fitting type of that kind.

#### Scenario: Large decimal literals are long
- **WHEN** `main` prints `sizeof(40000)`, `sizeof(0x9C40)` and `40000` with `%d`, `%d` and `%ld`
- **THEN** the screen shows `4`, `2` and `40000`

### Requirement: main receives argc and argv
A `main` declared `int main(int argc, char* argv[])` MUST receive the number of words on the command line and an array of pointers to them, NUL-terminated, followed by a null pointer. `argv[0]` MUST be the command word. Words MUST be split on spaces, and every word of the line, up to 126 after the command word, MUST be in the array. `int main(void)` MUST still work.

#### Scenario: Arguments
- **GIVEN** `args.c` that prints `argc` and then every `argv[i]` on its own line
- **WHEN** the operator runs `./args.asm one two`
- **THEN** the screen shows `3`, `./args.asm`, `one` and `two`

#### Scenario: More than eight arguments
- **GIVEN** the same program
- **WHEN** the operator runs `./args.asm 1 2 3 4 5 6 7 8 9 10`
- **THEN** the screen shows `11` and the last line is `10`

### Requirement: string.h and stdlib.h
`<string.h>` MUST declare `strlen`, `strcpy`, `strcmp`, `strcat`, `strchr`, `strstr`, `memcpy`, `memcmp` and `memset` with their C89 results; `memcmp` MUST compare as unsigned bytes. `<stdlib.h>` MUST declare `exit(status)`, which MUST flush and close every open stream and return to the shell.

#### Scenario: String functions
- **WHEN** a program copies `"ab"` into a buffer, appends `"cd"`, and prints `strlen`, `strcmp("ab", "ac") < 0`, `strchr(buf, 'c') - buf` and `strstr(buf, "bc") - buf`
- **THEN** the screen shows `abcd`, `4`, `1`, `2` and `1`

#### Scenario: memcmp
- **WHEN** a program prints `memcmp("abc", "abd", 3) < 0`, `memcmp("abc", "abd", 2)`, `memcmp("\xff", "a", 1) > 0` and `memcmp("a", "b", 0)`
- **THEN** the screen shows `1`, `0`, `1` and `0`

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
`<six.h>` MUST declare `mm_stash(main, bank, off, len)` and `mm_fetch(main, bank, off, len)`, which copy `len` bytes between main memory and aux bank 1–3 and return 0, or non-zero for a bad bank.

#### Scenario: Round trip through a bank
- **WHEN** a program stashes `"bank"` into bank 2 at offset 0, fetches it into a zeroed buffer, and prints it
- **THEN** the screen shows `bank`

### Requirement: Program limits
mcc MUST accept at least 254 functions and 254 file-scope variables, each counted with those of the library headers, 64 enum constants, 32 typedef names and 128 types in one program. Going past a limit MUST be an error that names it.

#### Scenario: Many functions
- **GIVEN** a source with 150 small functions that `main` calls
- **WHEN** it is compiled and run
- **THEN** the program prints the sum of their results

#### Scenario: The last function and the last global
- **GIVEN** a source without headers that has 254 functions, `main` among them, and 254 globals
- **WHEN** it is compiled and run
- **THEN** the last function gives the value of the last global

#### Scenario: One too many
- **GIVEN** the same source with one more function, or one more global
- **WHEN** it is compiled
- **THEN** mcc reports `too many functions`, or `too many globals`

### Requirement: mcc compiles its own source
mcc MUST compile the sources of both its halves, `bin/mcc.c` and `bin/mcg65.c` with the `src/mcc/` files they include, without an error, once `cpp` has preprocessed them, writing the `.asm` file beside the `.i` file.

#### Scenario: Self-compile
- **GIVEN** a root with a copy of `bin/mcc.c`, `bin/mcg65.c` and `src/mcc/` under `/stage`, and the `/lib/mcc` library
- **WHEN** the operator enters `cpp /stage/bin/mcc.c > /stage/mcc.i` and `mcc -overlay /stage/mcc.i`, and the same for `mcg65`
- **THEN** no error appears
- **AND** `/stage/mcc.asm` and `/stage/mcg65.asm` exist

### Requirement: Generated code uses fused helpers
mcc MUST emit at most one runtime helper call for pushing a constant, loading a local, reading a member through a local pointer, and applying a binary operator to a byte constant, and MUST work out operators on two constants itself. A program compiled this way MUST print what it printed before.

#### Scenario: A smaller image with the same output
- **GIVEN** a root with the mini-C compiler and the sample `examples/mcc/ops.c`
- **WHEN** the operator compiles and runs `ops.c`
- **THEN** the output is unchanged
- **AND** each line is the same whether its operands are constants or not

### Requirement: Overlay mode
`mcc -overlay file.c` MUST write each function into a segment of at most 16 KB, in a resident part and `.overlay` sections, so that a program larger than the main-memory budget loads and runs. A call between functions in different segments MUST preserve the caller's segment across the call. Without `-overlay` the output MUST be one image as before.

#### Scenario: Calls across segments
- **GIVEN** a root with `examples/mcc/many.c` (150 functions) and an overlay window forced to 2 KB
- **WHEN** the operator compiles it with `-overlay` and runs it
- **THEN** the shell shows `sum 11175`
- **AND** `many.asm` holds an `.overlay 1` line

#### Scenario: A function larger than the window
- **GIVEN** a source with one function whose code exceeds the window
- **WHEN** the operator compiles it with `-overlay`
- **THEN** mcc reports `function too large for an overlay: name`

### Requirement: Line markers
`#line N "file"` MUST set the line number and file name that errors report for the lines after it.

#### Scenario: An error after a marker
- **GIVEN** a source with `#line 40 "orig.c"` followed by a line with a syntax error
- **WHEN** it is compiled
- **THEN** the message starts with `orig.c:40:`

### Requirement: Preprocessor directives need cpp
Every directive but `#include <name.h>`, `#line` and `#pragma` MUST be an error that says to run `cpp` first.

#### Scenario: A define without cpp
- **GIVEN** a source whose line 1 is `#define N 1`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:1: run cpp first`

### Requirement: six.h binds the kernal and hardware for mcc
`<six.h>` MUST declare every `k_` and `mm_` function that `docs/six-h.md` describes, as it is written there, and its registers MUST have the addresses of `include/kernal.asm`. A difference MUST fail the tests.

#### Scenario: Draw from C
- **GIVEN** a program that includes `<six.h>` and calls `k_hplot(300, 10, 5)` on hires page 1
- **WHEN** it is built with `cpp`, `mcc` and `asm` and run
- **THEN** the byte at column 300, row 10 of page 1 is 5

#### Scenario: A call with nine arguments
- **WHEN** a program copies a rectangle with `mm_rectkey`
- **THEN** the bytes equal to the key are left out and the others are copied

### Requirement: The compiler tools use a small header
`<sixsys.h>` MUST declare `mm_stash`, `mm_fetch`, `six_stat` and `six_queue` only. A program MUST include `<six.h>` or `<sixsys.h>`, not both.

#### Scenario: mcc still compiles itself
- **WHEN** `mcc` compiles its own source with `-overlay`
- **THEN** the image is the one that ran

### Requirement: Static locals with long names
A static local MUST work for any function name and variable name of up to 31 characters each, and two that differ MUST stay apart.

#### Scenario: Names that share their first 20 characters
- **GIVEN** a function `draw_mountains` with static locals `height_one` and `height_two` set to 1 and 2
- **WHEN** the program prints both
- **THEN** the screen shows `1` and `2`

### Requirement: Functions take up to nine parameters
mcc MUST accept a function of nine parameters, and MUST report `too many parameters` for ten.

#### Scenario: Ten parameters
- **WHEN** `mcc` compiles a prototype with ten parameters
- **THEN** it prints `file.c:line: too many parameters`

### Requirement: Overlay mode goes on in the file
`mcc -overlay` MUST put the first six segments in the aux banks and up to 26 more in the image file, and calls MUST work between segments of either kind. A program that needs more than 32 segments MUST stop with `program needs more than 32 overlay segments`.

#### Scenario: More than six segments
- **GIVEN** `examples/mcc/many.c` and a segment size that gives more than six segments
- **WHEN** the operator compiles it with `-overlay` and runs it
- **THEN** the shell shows `sum 11175`
- **AND** `many.asm` holds an `.overlay 6` line

#### Scenario: Too many segments
- **WHEN** a source needs a 33rd segment
- **THEN** mcc reports `program needs more than 32 overlay segments` and leaves no output

### Requirement: Paged mode leaves the banks alone
`mcc -paged file.c` MUST write each function into a segment that stays in the image file, at most 26 of them. Loading and running the program MUST NOT write aux banks 2 and 3 except where the program does so itself. More than 26 segments MUST be the same error as in overlay mode.

#### Scenario: A paged program draws in hires
- **GIVEN** a program that plots on hires page 1 from functions in several segments and reads the pixels back
- **WHEN** it is built with `-paged` and run
- **THEN** every pixel it plotted has its color and every other byte of banks 2 and 3 is what it was before the run

#### Scenario: Built by either assembler
- **WHEN** `many.c` compiled with `-paged` runs from its `.asm` and from the image `asm` writes
- **THEN** both show `sum 11175`

### Requirement: A program reads its own image while it runs
A program with segments in the file MUST read them from the image it was started from, also after it changes directory or another image is renamed over that path. It holds one file handle while it runs, and MUST release it when `main` returns or `exit` is called.

#### Scenario: The directory changes
- **GIVEN** a paged program that changes the working directory and then calls into another segment
- **WHEN** it is run by a relative path
- **THEN** the call works

#### Scenario: The image is replaced
- **GIVEN** a paged program that renames another file over its own image and then calls into another segment
- **WHEN** it runs
- **THEN** the call runs the code of the original image

#### Scenario: Three files are left
- **WHEN** a paged program opens files until one fails
- **THEN** three opens succeed

### Requirement: A segment that cannot be read ends the program
When a program cannot open its image, find its segments there, or read one in full, it MUST print `mcc: cannot read the program's segments` and end with status 1. It MUST NOT run code from a segment that was read in part.

#### Scenario: The handle was closed
- **GIVEN** a paged program that stores the close-all command and then calls into another segment
- **WHEN** it runs
- **THEN** the message is shown and the shell prompts again

### Requirement: Pragmas page some functions
The functions after `#pragma paged` MUST go into a new segment that stays in the image file, and those after `#pragma resident` into main memory, without an option on the command line. Calls MUST work between them in every direction. File-scope data MUST stay in main memory. Any other pragma MUST be ignored.

#### Scenario: Calls in every direction
- **GIVEN** a program whose resident and paged functions call each other, also a paged one that calls a resident one that calls another segment
- **WHEN** it is built with `cc`, which is given no option, and run
- **THEN** it prints what it prints without the pragmas
- **AND** the assembly holds an `.overlay` line for each `#pragma paged`

#### Scenario: A pragma after a function
- **GIVEN** a source whose first `#pragma paged` or `#pragma resident` comes after a function
- **WHEN** mcc compiles it
- **THEN** it reports `#pragma after the first function`

### Requirement: What stays in memory is called directly
In a program with segments, a call to a library function or to a resident function defined before it MUST be a plain `JSR`, without a segment load.

#### Scenario: printf from an overlay program
- **WHEN** a program with segments calls `printf`
- **THEN** its assembly holds `JSR F_printf`

### Requirement: Far calls spare the hardware stack
A call from one overlay segment to another MUST take no more bytes of the 6502's stack than a plain call. The caller's address and segment MUST wait in page `$0300`, which has room for 85 such calls inside one another. One more MUST end the program with status 1 and the message `mcc: too many calls between segments`.

#### Scenario: Deep recursion across segments
- **WHEN** `mcc`, which is split into segments, compiles its own source
- **THEN** it ends, and writes the assembly of the image that ran

#### Scenario: One call too many
- **GIVEN** two functions in segments of their own that call each other
- **WHEN** `main` and 85 of these calls are inside one another
- **THEN** the program prints `mcc: too many calls between segments` and ends with status 1

### Requirement: Deep nesting works or is an error
mcc MUST compile eight parentheses, calls or `if` statements inside one another. A source that nests deeper than its stack allows MUST stop with `nested too deeply` and the line, and MUST NOT crash the compiler.

#### Scenario: Eight deep
- **WHEN** a program computes `(1+(1+(1+(1+(1+(1+(1+(1+x))))))))` with `x` 1
- **THEN** it compiles and the value is 9

#### Scenario: Twenty deep
- **WHEN** a source has 20 calls inside one another on line 4
- **THEN** mcc reports `file.c:4: nested too deeply` and writes no `.asm` file

### Requirement: The arms of a conditional have one type
The value of `a ? b : c` MUST have the common type of `b` and `c`, whichever arm is taken: integers convert as for the arithmetic operators, and a pointer beside an integer 0 or a `void *` gives a pointer.

#### Scenario: A long beside a char
- **WHEN** `v` is a `char` of 1
- **THEN** `v ? 65536L : v` is 65536 and `v ? v : 65536L` is 1

#### Scenario: A negative int beside a long
- **WHEN** `n` is an `int` of -2
- **THEN** `n ? n : 5L` is -2 as a `long`

#### Scenario: A pointer beside 0
- **WHEN** `p` points to an `int` of 7
- **THEN** `*(1 ? p : 0)` is 7

### Requirement: Random expressions have their C89 values
Expressions of `char`, `signed char`, `int`, `unsigned`, `long` and `unsigned long` MUST have the value that C89 gives them with a 16-bit `int`, where signed overflow wraps. The tests MUST check this with at least 500 random expressions from a fixed seed, over every operator, casts, assignments, locals and globals.

#### Scenario: A fixed seed
- **WHEN** the tests run
- **THEN** every program prints the values that the test worked out, and a wrong one is reported with its expression

### Requirement: A shift has the type of its left side
The result of `<<` and `>>` MUST have the promoted type of the left side, whatever the type of the count, also when the left side is a constant.

#### Scenario: A constant shifted by a long
- **WHEN** `n` is a `long` of 12
- **THEN** `0L + (13 << n)` is -12288

### Requirement: Declarators nest
mcc MUST read C89 declarators and abstract declarators with parentheses: pointers to arrays and to functions, arrays of pointers to functions, and functions that return them. A declaration MAY declare functions and variables together, and a function MAY be declared inside another one.

#### Scenario: A pointer to an array
- **GIVEN** `char arr[2][4], (*p)[4]` and `p = arr`
- **WHEN** `arr[1][3]` is 2
- **THEN** `p[1][3]` is 2

### Requirement: Function pointers
The name of a function MUST be a value that converts to a pointer to it, with or without `&`. A call through a pointer, `p(...)` or `(*p)(...)`, MUST pass arguments as a direct call does: converted to the parameters of its type, or promoted when the type is `()` or for the arguments of `...`. The wrong number of arguments for a prototype MUST be an error. It MUST work for functions in overlay segments and of the library.

#### Scenario: A table of functions
- **GIVEN** `long (*ops[2])(long, int) = {add, sub}`
- **WHEN** a program prints `ops[0](70000, 5)` and `(*ops[1])(70000, 5)` with `%ld`
- **THEN** the screen shows `70005` and `69995`

#### Scenario: Between segments
- **GIVEN** each function in a segment of its own
- **WHEN** `main` calls another one through a pointer
- **THEN** the result is that of a direct call

### Requirement: Names end with their block
A struct or union tag, a typedef name and an enum constant MUST be visible from their declaration to the end of the block, and hide the same name outside. A variable hides a typedef name. A label MAY have the name of anything else.

#### Scenario: A tag in an inner block
- **GIVEN** `struct T { int x; }` and in a block `struct T { char y; }`
- **WHEN** `sizeof(struct T)` is taken in the block and after it
- **THEN** it is 1 and 2

### Requirement: String literals side by side
String literals with only space or line ends between them MUST be one string.

#### Scenario: Two lines
- **WHEN** a program prints `"abc"` and `"def"` written on two lines
- **THEN** the screen shows `abcdef`

### Requirement: Repeated definitions of a global
A global without an initializer MAY be defined again, with the same type and at most one initializer. An `extern` global that is used and never defined MUST be an error, and one that is not used MUST NOT.

#### Scenario: One initializer
- **WHEN** a source has `int x; int x = 3; int x;`
- **THEN** `x` starts as 3

### Requirement: Inner braces may be left out
In a list in braces, an inner array or struct without braces MUST take as many of the values that follow as it has members.

#### Scenario: Pairs in one list
- **GIVEN** `struct { char c[2]; int n; } a[] = {1, 2, 300, 4, 5, 600}`
- **THEN** `a` has 2 elements and `a[1].n` is 600

### Requirement: memchr and strcspn
`<string.h>` MUST have `memchr(p, c, n)`, the first byte `c` in `n` bytes or 0, and `strcspn(s, set)`, the number of characters before the first one of `set`, for a string of up to 255 characters and a set of up to 8.

#### Scenario: Across a page
- **WHEN** a program searches 600 bytes for one that is the last
- **THEN** `memchr` returns its address, and 0 for 599 bytes

### Requirement: Places in globals are constants
The initializer of a global pointer MUST accept the address of a place in a global: `&`, a name, and constant indexes and members behind it, or an array without the `&`, and then constants added or taken away in steps of what is pointed at. Anything whose address is not known before the program runs MUST be an error.

#### Scenario: An element
- **GIVEN** `int a[3] = { 1, 2, 3 }; int* p = &a[2]; int* q = a + 1;`
- **WHEN** `main` prints `*p` and `*q`
- **THEN** the screen shows `3` and `2`

#### Scenario: An index that is a variable
- **WHEN** `mcc` compiles `int* p = &a[i];` at file scope
- **THEN** it prints `file.c:line: not a constant`

### Requirement: An initializer that is cut gives a warning
When a constant initializer has bits that its type has no room for, mcc MUST print `file.c:line: warning: n does not fit`, keep the low bytes, and go on. It MUST NOT warn about a value that a cast has cut.

#### Scenario: Over a byte
- **WHEN** `mcc` compiles `unsigned char c = 300;` in line 2
- **THEN** it prints `file.c:2: warning: 300 does not fit`, and `c` starts with 44

### Requirement: Random programs print what they should
A test MUST compile and run programs from a fixed seed with functions, parameters, loops, `switch`, arrays, structs and pointers, in main memory, in segments and paged, and MUST compare all that they print with values worked out by the host.

#### Scenario: A wrong routine
- **GIVEN** a routine of the library that gives a wrong value
- **WHEN** the test runs
- **THEN** it fails, and shows the seed and the source of the program

### Requirement: Tests branch directly where they reach
The code that `mcc` writes for a test MUST branch to its label without a `JMP` when the label is in reach of a branch.

#### Scenario: A short if
- **WHEN** `if (n) { n = 1; }` is compiled
- **THEN** the program has no `JMP` for the test

### Requirement: Short code for tests, constants and globals
A test of a comparison MUST branch on the flags that the comparison leaves. A test of a `char` or `int` variable that is global MUST look at the variable without a copy. A constant below 256 MUST take at most 5 bytes to load. An operator that takes a local operand without a push MUST take a global one like that too.

#### Scenario: A test after a compare
- **WHEN** `if (w < 5) { gw = 9; }` is compiled
- **THEN** a branch follows the call of the comparison

#### Scenario: A global on the right side
- **WHEN** `w = w - gw;` is compiled for an `int gw` outside the function
- **THEN** nothing is pushed

### Requirement: A switch on bytes
When all cases of a `switch` are from 0 to 255, each MUST be one compare and one branch, and a value outside of that range MUST go to `default`.

#### Scenario: A value above a byte
- **WHEN** `switch (259)` has `case 3` and `default`
- **THEN** `default` runs

### Requirement: Many values on a line
The compiler MUST write the bytes of initialized data and strings with up to 32 on each `.byte` line, and MUST start a new line for each object, string and address.

#### Scenario: A table
- **WHEN** `char t[40] = {1, 2, 255};` is compiled
- **THEN** there is a line with 32 values and one with 8

### Requirement: Names of 31 characters
Every name MAY have up to 31 characters, all of which count. A longer one MUST stop with `name too long`.

#### Scenario: Two that differ at the end
- **GIVEN** two functions whose names of 31 characters differ in the last one
- **WHEN** a program calls both
- **THEN** each call reaches its own

### Requirement: extern in a function
`extern` with a declaration inside a function MUST name the global, for the rest of the block.

#### Scenario: Defined below
- **GIVEN** `main` with `extern int g;`, and `int g = 4;` below it
- **WHEN** `main` prints `g`
- **THEN** the screen shows `4`

### Requirement: Warnings about likely mistakes
`mcc` MUST print a warning with the file and line, and go on, for a constant that `=` or an initializer cuts, for a function that has a value and can end without `return`, and for a local that no expression names. `main` MAY end without `return`. What follows `exit()`, a loop without an end, or an `if` or `switch` whose every way leaves MUST NOT count as an end.

#### Scenario: No return
- **WHEN** `int f(int n) { if (n) { return 1; } }` is compiled
- **THEN** `file.c:1: warning: no return at the end of f` appears

#### Scenario: Every way returns
- **WHEN** `int f(int n) { if (n) return 1; else return 2; }` is compiled
- **THEN** there is no warning

#### Scenario: An unused variable
- **WHEN** a block has `int c;` and does not name `c` again
- **THEN** `warning: unused variable: c` appears

### Requirement: Assembly of a program
`#include "name.asm"` MUST add that file to the program, in main memory, with and without overlays. The program MUST be able to call a label `F_name` through a prototype, and the file MUST be able to use the globals of the program as `GV_name` and the routines of the library.

#### Scenario: A routine in assembly
- **GIVEN** `mix.asm` with the label `F_mix`, and `int mix(char a, int b);` in the source
- **WHEN** the program calls `mix(3, 1234)`
- **THEN** it gets what the routine left in `MCAC`

#### Scenario: An edit
- **WHEN** `mix.asm` is changed after a build and the program is started in the shell
- **THEN** it is built again

### Requirement: Interrupt handlers in C
`irq_every(cycles, f)` of `<irq.h>` MUST have the timer call `f` every so many cycles until `irq_stop()`. A handler that uses `int`, `char`, globals and such functions MUST NOT change what the interrupted program computes.

#### Scenario: Work under interrupts
- **WHEN** a program that divides, multiplies and calls functions runs with a handler that does so too
- **THEN** it prints the same sum as without the handler

#### Scenario: Stopped
- **WHEN** `irq_stop()` has returned
- **THEN** the handler is not called again

### Requirement: A header is read once
`mcc` MUST read a header of `/lib/mcc` at its first `#include <name.h>` only.

#### Scenario: A type is in the header
- **WHEN** a program includes `<stdio.h>` twice
- **THEN** it compiles

### Requirement: A NUL inside a string
A string literal MAY have `\0` inside, and MUST NOT change what other literals are.

#### Scenario: Three strings
- **WHEN** a program has `"a\0b"` and then prints `"first"`
- **THEN** `first` is printed

### Requirement: Blocks from standard input are text
`fread` from `stdin` MUST give a new line for each return, as `fgetc` does.

#### Scenario: Lines from a pipe
- **WHEN** a program reads two lines from a pipe with one `fread`
- **THEN** both end with a new line

### Requirement: The assembly can name the lines of the source
With `-g`, `mcc` MUST write a comment `;@line file` before the code of each statement, and before what a statement adds behind another one inside it. `;@0` MUST end them. The assembled bytes MUST be the same as without `-g`.

#### Scenario: A loop
- **WHEN** `mcc -g` compiles a `while` on line 4 whose body is on line 5
- **THEN** the jump back stands behind `;@4 t.c`

### Requirement: The assembly can name the variables of the source
With `-g`, `mcc` MUST write comments that give the name, type and place of each parameter, local, `static` and global, where a local's scope begins and ends, and the members of each struct and union. The assembled bytes MUST be the same as without `-g`, and `mcc` MUST still compile itself.

#### Scenario: A local in a block
- **WHEN** a block declares `int n`
- **THEN** the comment stands before the code that can use `n`, and another marks the end of the block

#### Scenario: The same program
- **WHEN** a program with structs, blocks and statics is compiled with and without `-g`
- **THEN** both assemble to the same image

### Requirement: Register variables
A `char`, `int`, `unsigned` or pointer that a function declares `register`, as a local or a parameter, MUST be kept in zero page while there is room for it, which is for eight at once. One more, or one of another type, MUST work as a variable without the word.

#### Scenario: A counter
- **WHEN** `register int i;` counts a loop
- **THEN** the loop's code uses the variable in zero page, without the frame

#### Scenario: Nine of them
- **WHEN** a function declares nine `register int` variables, gives each a value and prints their sum
- **THEN** the sum is right

#### Scenario: A register parameter
- **WHEN** a function with `register char* p` walks a string and returns its length
- **THEN** the length is right, and the caller's pointer is unchanged

### Requirement: Register variables survive calls
A call MUST leave the `register` variables of its caller as they were, also when the function calls itself, is called through a pointer, is in another segment, or is an interrupt handler of `<irq.h>`.

#### Scenario: Recursion
- **WHEN** a recursive function keeps its argument in a `register` variable and uses it after the call of itself
- **THEN** the result is the same as without `register`

#### Scenario: Across segments
- **WHEN** a program with `register` variables is built with `-overlay` and calls between segments
- **THEN** it prints what it prints without `-overlay`

#### Scenario: Under interrupts
- **WHEN** the timer calls a handler with `register` variables while the program loops with its own
- **THEN** the program prints the same sum as without the handler

### Requirement: A register variable has no address
`&` on a variable declared `register` MUST be an error that names it.

#### Scenario: The address of a register variable
- **WHEN** `register int r; f(&r);` is compiled
- **THEN** `mcc` reports `address of register variable: r` with the file and line

### Requirement: Bytes are worked on in place
For `+`, `-`, `&`, `|` and `^` of two operands that are each an unsigned byte variable or a constant below 256, `mcc` MUST write the instructions in place, without a call. The result MUST be that of `int` arithmetic when it is used as an `int`.

#### Scenario: A sum that is stored in a byte
- **WHEN** `c = a + b;` is compiled for three `unsigned char` variables
- **THEN** the statement has no `JSR`

#### Scenario: A sum above a byte
- **WHEN** `n = a + b;` runs with `unsigned char` values 200 and 100 and an `int n`
- **THEN** `n` is 300

#### Scenario: A difference below zero
- **WHEN** `n = a - b;` runs with `unsigned char` values 1 and 2 and an `int n`
- **THEN** `n` is -1

### Requirement: A test of bytes branches on a compare
A test that compares an unsigned byte variable with another, or with a constant below 256, MUST be a load, at most one `CMP`, and branches, without a call. The same comparison used as a value MUST be 0 or 1.

#### Scenario: A loop to a constant
- **WHEN** `while (c < 200)` is compiled for an `unsigned char c`
- **THEN** the test has a `CMP` and no `JSR`

#### Scenario: The value of a comparison
- **WHEN** `n = c < 200;` runs with `c` 199, and then 200
- **THEN** `n` is 1, and then 0

### Requirement: A test of a register word is written in place
A test that compares a `register` variable of two bytes with a constant or another `register` variable MUST have no call, and MUST be right for the whole range of its type, signed or unsigned.

#### Scenario: Signed limits
- **WHEN** `register int i` is -32768 and is compared with 1 by `<`
- **THEN** the test is true

#### Scenario: Unsigned limits
- **WHEN** `register unsigned u` is 65535 and is compared with 1 by `<`
- **THEN** the test is false

### Requirement: Increments happen in place
`++`, `--`, `+= 1` and `-= 1` on a global or `register` variable of one or two bytes MUST be an `INC` or `DEC` of the variable when the statement does not use the value. When the value is used, it MUST be the old one behind the variable and the new one before it.

#### Scenario: Carry into the high byte
- **WHEN** `++n;` runs for a global `int n` of 255, and then `--n;`
- **THEN** `n` is 256, and then 255

#### Scenario: Both values
- **WHEN** `a = i++; b = ++i;` runs with `i` 5
- **THEN** `a` is 5 and `b` is 7

### Requirement: A byte indexes an array directly
An element of a global array of at most 256 bytes, with elements of 1 or 2 bytes and an `unsigned char` variable as its index, MUST be read and written with an indexed instruction. So MUST a byte behind a `register` pointer.

#### Scenario: A table of bytes
- **WHEN** `s += t[i];` is compiled for `unsigned char` `s`, `i` and `t[200]`
- **THEN** the element is read with `,Y` and the statement has no `JSR`

#### Scenario: A table of words
- **WHEN** `t[i]` is written and read back for `int t[128]` with `i` 0 and 127
- **THEN** both elements have their values and the ones beside them are unchanged

### Requirement: Fast loops
The samples of `examples/mcc/speed.c` MUST stay within these cycles: the sieve of 1,024 flags with `register` variables 450,000, the sum of 200 bytes with them 12,000, and the same sum without them 41,000.

#### Scenario: The limits hold
- **WHEN** `speed.c` is compiled and each of its functions is timed
- **THEN** each has the right result and takes no more than its limit

### Requirement: Benchmarks of speed and size
Each program of `examples/mcc/bench` MUST have its cycles and the bytes of its image recorded, with and without `register`. A build in which one of these numbers is more than 2% above the recorded one MUST fail the tests.

#### Scenario: A program gets slower or larger
- **WHEN** a change of `mcc` makes a benchmark take 3% more cycles or bytes
- **THEN** the test names the program and both numbers

### Requirement: Faster code is not larger
The image of an existing program MUST NOT be larger than before this requirement when its source is unchanged.

#### Scenario: The largest programs
- **WHEN** `chess`, `lunar`, `rails`, `sudoku` and `xmas` are built
- **THEN** none is larger than the size recorded for it before the change
