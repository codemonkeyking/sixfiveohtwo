# Spec Delta

## ADDED Requirements

### Requirement: go65.h binds the kernal and hardware for mcc
`<go65.h>` MUST declare every `k_` and `mm_` function of the cc65 header `include/go65.h`, with the same name, argument order and return value. A function present in one header and missing from the other MUST fail the tests.

#### Scenario: Draw from C
- **GIVEN** a program that includes `<go65.h>` and calls `k_hplot(300, 10, 5)` on hires page 1
- **WHEN** it is built with `cpp`, `mcc` and `asm` and run
- **THEN** the byte at column 300, row 10 of page 1 is 5

#### Scenario: A call with nine arguments
- **WHEN** a program copies a rectangle with `mm_rectkey`
- **THEN** the bytes equal to the key are left out and the others are copied

### Requirement: The compiler tools use a small header
`<go65sys.h>` MUST declare `mm_stash`, `mm_fetch`, `go65_stat` and `go65_queue` only, for cc65 and for mcc. A program MUST include `<go65.h>` or `<go65sys.h>`, not both.

#### Scenario: mcc still compiles itself
- **WHEN** `mcc` compiles its own source with `-overlay` and the result compiles `hello.c`
- **THEN** the output is the same as that of the cc65 build

### Requirement: Static locals with long names
A static local MUST work for any function name and variable name of up to 15 characters each, and two that differ MUST stay apart.

#### Scenario: Names that share their first 20 characters
- **GIVEN** a function `draw_mountains` with static locals `height_one` and `height_two` set to 1 and 2
- **WHEN** the program prints both
- **THEN** the screen shows `1` and `2`

### Requirement: Functions take up to nine parameters
mcc MUST accept a function of nine parameters, and MUST report `too many parameters` for ten.

#### Scenario: Ten parameters
- **WHEN** `mcc` compiles a prototype with ten parameters
- **THEN** it prints `file.c:line: too many parameters`
