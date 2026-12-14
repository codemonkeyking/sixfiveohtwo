# c-toolchain Specification

## Purpose

Build a pinned cc65 toolchain for this repo and turn a C source file into a 6502 load image that the simulator can run.

## Requirements

### Requirement: The repo builds a pinned cc65
`make cc65` MUST build the cc65 release named in the repo from source into `tools/cc65/`. When that version is already built, it MUST do nothing. `tools/` MUST be git-ignored. CI MUST build or restore the same version before tests and Godog run.

#### Scenario: Build once
- **GIVEN** no `tools/cc65/`
- **WHEN** a developer runs `make cc65`
- **THEN** `tools/cc65/bin/cl65 --version` prints the pinned version

#### Scenario: Already built
- **GIVEN** `tools/cc65/` holds the pinned version
- **WHEN** a developer runs `make cc65` again
- **THEN** nothing is rebuilt

### Requirement: The host finds cl65
`go65` MUST take the cc65 directory from `-cc65 dir`. Without the flag it MUST use `$GO65_CC65`, and then `tools/cc65` beside the repo. When `cl65` is missing there, compiling a `.c` file MUST fail with `cc65 not found: <dir>`, and nothing MUST load.

#### Scenario: Missing toolchain
- **GIVEN** `-cc65 /nowhere`
- **WHEN** the shell runs `./hello.c`
- **THEN** the shell prints `./hello.c: cc65 not found: /nowhere`
- **AND** memory is unchanged

### Requirement: A C file compiles to a load image
The host MUST compile a `.c` file with the `go65` target and its runtime. The result MUST be a load image whose first two bytes are its little-endian load address (`$0800`), the format the shell, `L`, and `mon path` already load. Build files MUST go to a temporary host directory outside the mounted root. A compile or link error MUST fail with the first line `cl65` printed, and nothing MUST load.

#### Scenario: Compile hello
- **WHEN** `examples/hello.c` is compiled
- **THEN** the image starts with bytes `00 08`

#### Scenario: Syntax error
- **GIVEN** `bad.c` holds `int main( {`
- **WHEN** the shell runs `./bad.c`
- **THEN** the shell prints `./bad.c: ` followed by cl65's first error line
- **AND** the prompt returns with memory unchanged
