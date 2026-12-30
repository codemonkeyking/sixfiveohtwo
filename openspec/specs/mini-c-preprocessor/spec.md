# mini-c-preprocessor Specification

## Purpose

`cpp`, the preprocessor that runs before `mcc` in the machine: macros, conditions, quoted includes and line markers.

## Requirements

### Requirement: cpp writes the preprocessed source
`cpp file.c` MUST write the preprocessed text to standard output, with comments replaced by a space and each directive line replaced by a blank line or a `#line` marker, and MUST exit with an error that names the file and line when the source cannot be preprocessed.

#### Scenario: Redirect to a file
- **GIVEN** `hello.c` with a `#define GREETING "hello"` that `main` prints
- **WHEN** the operator enters `cpp hello.c > hello.i` and then `mcc hello.i` and `./hello.asm`
- **THEN** the screen shows `hello`

### Requirement: Object-like macros
`#define NAME text` MUST replace each later `NAME` token with `text` until `#undef NAME` or the end of the source. The text MAY name other macros, which MUST be replaced in turn, and a macro MUST NOT be replaced inside its own text. A macro defined twice with different text MUST be an error. Names inside string and character literals MUST NOT be replaced. `cpp` MUST hold 512 macros of 200 characters each, and a text too long to hold MUST be an error.

#### Scenario: Nested macros
- **GIVEN** `#define BASE 256` and `#define TOP (BASE + 1)`
- **WHEN** `TOP` is preprocessed
- **THEN** the output holds `(256 + 1)`

#### Scenario: A name in a string
- **GIVEN** `#define N 1` and `printf("N")`
- **WHEN** the source is preprocessed
- **THEN** the string is `"N"`

#### Scenario: Long macros
- **GIVEN** 512 macros of 200 characters each
- **WHEN** a source that uses each of them is preprocessed
- **THEN** each use is replaced by its own macro's text

### Requirement: Function-like macros
`#define NAME(a, b) text` MUST replace `NAME(x, y)` with `text` after replacing each parameter with its argument, which MUST be macro-expanded first unless it is an operand of `#` or `##`. `#a` MUST give the argument as a string literal, and `x ## y` MUST join the two tokens. A use with the wrong number of arguments MUST be an error.

#### Scenario: Square
- **GIVEN** `#define SQ(x) ((x) * (x))`
- **WHEN** `SQ(1 + 2)` is preprocessed
- **THEN** the output holds `((1 + 2) * (1 + 2))`

#### Scenario: Stringize and paste
- **GIVEN** `#define S(a) #a` and `#define J(a, b) a ## b`
- **WHEN** `S(hi)` and `J(x, 1)` are preprocessed
- **THEN** the output holds `"hi"` and `x1`

### Requirement: Conditional directives
`#ifdef`, `#ifndef`, `#if`, `#elif`, `#else` and `#endif` MUST keep or drop the lines between them. `#if` and `#elif` MUST evaluate an integer constant expression with `defined NAME`, `defined(NAME)`, the C operators on integers, and macro replacement, where an unknown name is 0. Conditionals MUST nest, and an unmatched `#else`, `#elif` or `#endif`, or a missing `#endif`, MUST be an error.

#### Scenario: Nested conditionals
- **GIVEN** `#define A 2`, then `#if A > 1 && defined(A)` around `int x;` and an `#else` branch with `int y;`
- **WHEN** the source is preprocessed
- **THEN** the output holds `int x;` and not `int y;`

#### Scenario: A missing endif
- **GIVEN** a source with `#ifdef A` and no `#endif`
- **WHEN** it is preprocessed
- **THEN** cpp reports `unterminated #ifdef`

### Requirement: Includes and line markers
`#include "name.h"` MUST be replaced by the preprocessed text of `name.h`, read from the including file's directory, with `#line` markers before and after so a later error names the right file and line; includes MUST nest at least four deep and a missing file MUST be an error. `#include <name.h>` MUST be copied through unchanged. `#line N "file"` MUST set the line number and name for what follows, and `#error text` MUST stop with that text.

#### Scenario: A quoted include
- **GIVEN** `main.c` includes `"defs.h"`, which has an error on its line 3
- **WHEN** `cpp main.c > main.i` and `mcc main.i` run
- **THEN** mcc reports `defs.h:3:` and the message

#### Scenario: A system include passes through
- **GIVEN** a source that includes `<stdio.h>`
- **WHEN** it is preprocessed
- **THEN** the `#include <stdio.h>` line is in the output

### Requirement: Macros of a system header
At `#include <name.h>`, `cpp` MUST define the macros in `/lib/mcc/name.def` when that file exists, and MUST pass the `#include` line through either way. Including the header twice MUST NOT be an error. Later lines MUST keep their line numbers in errors.

#### Scenario: A register name
- **GIVEN** a source that includes `<six.h>` and stores to `SNDVOL`
- **WHEN** it is preprocessed
- **THEN** the output holds `#include <six.h>` and the register's address `0x0930` in place of the name

#### Scenario: A header without macros
- **WHEN** a source that includes `<stdio.h>` is preprocessed
- **THEN** the line passes through and no error is shown

#### Scenario: The same header from two files
- **GIVEN** `main.c` and the `defs.h` it includes, which both include `<six.h>`
- **WHEN** `main.c` is preprocessed
- **THEN** no error is shown

### Requirement: The pragmas of mcc pass through
`cpp` MUST write `#pragma paged` and `#pragma resident` to its output, and MUST drop every other pragma.

#### Scenario: Three pragmas
- **GIVEN** a source with `#pragma resident`, `#pragma static-locals (push, on)` and `#pragma paged`
- **WHEN** `cpp` reads it
- **THEN** the output holds the first and the last, and not `static-locals`

### Requirement: mcc builds cpp
`mcc` MUST compile `bin/cpp.c`, once `cpp` has preprocessed it, without an error, and the program it writes MUST be the `cpp` in `examples/bin`.

#### Scenario: Compile cpp
- **GIVEN** a root with the mini-C compiler and `bin/cpp.c`
- **WHEN** the operator enters `cpp bin/cpp.c > bin/cpp.i` and `mcc bin/cpp.i`
- **THEN** no error appears
- **AND** `bin/cpp.asm` exists

#### Scenario: The image is its source
- **WHEN** `asm` assembles that `bin/cpp.asm`
- **THEN** the image is `examples/bin/cpp`, byte for byte

### Requirement: -d lists what cpp reads
`cpp -d dir/name.c` MUST also write `dir/.name.d`: the files that the source includes, at any depth, and for `<x.h>` those of the library with that name, a name on each line and before the file is opened, and a line with a dot at the end. A name MUST start at `dir`, or with a slash. A run that fails MUST leave the list without the dot. Without `-d` it MUST NOT write a list.

#### Scenario: An include and what it includes
- **GIVEN** `src/p.c`, which includes `../lib/one.h`, which includes `two.h`
- **WHEN** the operator enters `cpp -d src/p.c`
- **THEN** `src/.p.d` has `../lib/one.h`, `../lib/two.h` and a dot

### Requirement: Assembly passes through
`cpp` MUST write `#include "name.asm"` to its output with the path as it is from the directory of the source, and MUST put the file on the list of `-d`. A file that is missing MUST be an error with the file and line of the `#include`.

#### Scenario: In a header
- **GIVEN** `bin/p.c` includes `../kit/mix.h`, which includes `fast/mix.asm`
- **THEN** the output has `#include "../kit/fast/mix.asm"`

#### Scenario: Missing
- **WHEN** the file is not there
- **THEN** `cpp` prints `p.c:2: cannot open mix.asm`

### Requirement: Text around a macro in an argument
When a macro with arguments is used inside the argument of another macro, or in an `#if`, `#elif` or `#line`, all text before and after it MUST be kept in its order.

#### Scenario: Text before a nested call
- **GIVEN** `#define S(y) (y)`
- **WHEN** `x = S(b + S(1));` is preprocessed
- **THEN** the output holds `b +` before the inner `(1)`

#### Scenario: Two calls in one argument
- **GIVEN** `#define I(g) f(g)` and `#define S(y) (y)`
- **WHEN** `I(S(1) + S(2));` is preprocessed
- **THEN** the output holds `(1)`, `+` and `(2)` in this order

#### Scenario: As a string and as a value
- **GIVEN** `#define T(c) #c`, `#define E(g) f(T(g), (g))` and `#define S(y) (y)`
- **WHEN** `E(a[S(1)]);` is preprocessed
- **THEN** there is no error
- **AND** both the string and the value begin with `a[`

#### Scenario: In a condition
- **GIVEN** `#define S(y) (y)`
- **WHEN** lines between `#if (3 + S(1)) == 4` and `#endif` are preprocessed
- **THEN** the lines are kept
