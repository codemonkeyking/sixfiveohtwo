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
mcc MUST accept function definitions and prototypes with parameters, `int` (16-bit signed), `char` (8-bit unsigned) and pointers to them, `void` returns, local variables, assignment, binary `+` and `-`, unary `-`, calls, `return`, and decimal, character and string literals with `\n`, `\t`, `\\`, `\'`, `\"` and `\0`. Parameters and locals MUST be private to each call, so a function can call itself.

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
