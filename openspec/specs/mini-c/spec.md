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
mcc MUST accept function definitions and prototypes with parameters, `int` (16-bit signed), `char` (8-bit unsigned) and pointers to them, `void` returns, local variables, assignment, the operators, conditional expression and `if`/`else` statement defined in the requirements below, unary `-`, calls, `return`, and decimal, character and string literals with `\n`, `\t`, `\\`, `\'`, `\"` and `\0`. Parameters and locals MUST be private to each call, so a function can call itself.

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
- **GIVEN** `loop.c` whose line 3 is `while (1) {}`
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

### Requirement: if and else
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

#### Scenario: Loops are still unsupported
- **GIVEN** a source with `while (1) { }`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:2: unsupported: while` and leaves any old `.asm` alone
