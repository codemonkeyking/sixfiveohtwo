## MODIFIED Requirements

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

### Requirement: mcc compiles its own source
mcc MUST compile its own source, `bin/mcc.c` with the `src/mcc/` files it includes, without an error, once `cpp` has preprocessed it, writing the `.asm` file beside the `.i` file.

#### Scenario: Self-compile
- **GIVEN** a root with a copy of `bin/mcc.c` and `src/mcc/` under `/stage`, and the `/lib/mcc` library
- **WHEN** the operator enters `cpp /stage/bin/mcc.c > /stage/mcc.i` and `mcc /stage/mcc.i`
- **THEN** no error appears
- **AND** `/stage/mcc.asm` exists

## ADDED Requirements

### Requirement: Line markers
`#line N "file"` MUST set the line number and file name that errors report for the lines after it.

#### Scenario: An error after a marker
- **GIVEN** a source with `#line 40 "orig.c"` followed by a line with a syntax error
- **WHEN** it is compiled
- **THEN** the message starts with `orig.c:40:`

### Requirement: Preprocessor directives need cpp
`#define`, `#undef`, `#if`, `#ifdef`, `#ifndef`, `#elif`, `#else` and `#endif` MUST be an error that says to run `cpp` first.

#### Scenario: A define without cpp
- **GIVEN** a source whose line 1 is `#define N 1`
- **WHEN** `mcc` compiles it
- **THEN** it prints `file.c:1: run cpp first`

## REMOVED Requirements

### Requirement: Object-like macros
**Reason**: Macros are expanded by `cpp`, which also does function-like macros and conditionals.
**Migration**: Run `cpp file.c > file.i`, then `mcc file.i`; the scenarios move to the `mini-c-preprocessor` capability.
