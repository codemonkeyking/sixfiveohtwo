# native-run Specification

## Purpose

In native build mode the shell runs a `.asm` or `.c` program by building it with `cc` inside the machine, so no host assembler or compiler is needed.

## Requirements

### Requirement: run builds, then runs
`run path args` MUST queue the stages `cc -u -o <path without extension>.img <path>` would queue (it shares their code, because queued lines run in order and a `cc` line queued by `run` would run its stages after the image) and then `./<path without extension>.img args`. A failing `cc` MUST stop the queue before the program runs.

#### Scenario: Run a C program
- **GIVEN** `bin/hi.c` and the toolchain images
- **WHEN** the operator enters `run bin/hi.c`
- **THEN** the program runs and `bin/hi.img` exists

### Requirement: Native mode runs sources through run
In native build mode, a command that resolves to a `.asm` or `.c` file MUST run through `run` with the command's arguments instead of the host assembler or compiler, except `/bin/splash.asm`, which the host MUST assemble as it does `/bin/sh.asm`. A resolved binary MUST load as before and take precedence over a source. A miss MUST report `command not found` as before.

#### Scenario: Run an assembly program in native mode
- **GIVEN** native mode and a root holding `bin/hello.asm` and the `asm` image
- **WHEN** the operator enters `hello`
- **THEN** the output is the same as in host mode

#### Scenario: Arguments reach the program
- **GIVEN** native mode and `bin/echo.asm`
- **WHEN** the operator enters `echo one two`
- **THEN** the screen shows `one two`

#### Scenario: The startup screen
- **GIVEN** native mode with all the tools in `/bin`
- **WHEN** the operator enters `splash`
- **THEN** it runs at once, and no `run` line is shown

### Requirement: Native mode falls back until the tools exist
While `/bin/run`, `/bin/cc`, `/bin/asm` (and for C `/bin/cpp` and `/bin/mcc`) are not load images that fit in memory, native mode MUST build with the host path.

#### Scenario: Bootstrap
- **GIVEN** native mode and a root holding only `bin/asm.c`
- **WHEN** the operator enters `asm`
- **THEN** it builds with the host compiler and runs

### Requirement: The mode is chosen by flag
`go65 -build host` MUST use the host assembler and compiler; `-build native` MUST use `run`. Without the flag, `-headless` MUST use host and an interactive `-root` MUST use native.

#### Scenario: Headless default
- **WHEN** `go65 -headless -root dir` runs a `.asm` program
- **THEN** the host assembler builds it
