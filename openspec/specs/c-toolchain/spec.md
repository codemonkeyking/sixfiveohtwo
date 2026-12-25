# c-toolchain Specification

## Purpose

Build a pinned cc65 toolchain for this repo and turn a C source file into a 6502 load image that the simulator can run.

## Requirements

### Requirement: The repo builds a pinned cc65
`make cc65` MUST build the cc65 release named in the repo from source into `tools/cc65/`. When that version is already built, it MUST do nothing. `tools/` MUST be git-ignored. CI MUST build or restore the same version before tests and features run.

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

### Requirement: A compiled C program is cached
After a successful compile, the host MUST save the load image in a cache directory outside the mounted root: `$GO65_CACHE`, else `go65` under the user cache directory. A later run of the same source MUST load the saved image without running cc65 unless the image is stale.

#### Scenario: Second run skips the compiler
- **GIVEN** `hello.c` was run once
- **WHEN** the shell runs `./hello.c` again
- **THEN** the program loads and runs
- **AND** cc65 is not run

### Requirement: A changed input makes the image stale
The image MUST be stale, and the host MUST recompile and save again, when the source, a header it included, `go65.h`, `go65.lib`, `go65.cfg`, or a cc65 binary has a modification time after the image's, or when the list of files the build read is missing. The image MUST also be stale when the source's modification time or size differs from the one recorded when it was built, so a source restored to an older time is recompiled.

#### Scenario: Edited source
- **GIVEN** `hello.c` is cached
- **WHEN** `hello.c` is saved with a later modification time and run
- **THEN** it is recompiled and the cached image is replaced

#### Scenario: Edited local header
- **GIVEN** `main.c` includes `"val.h"` and is cached
- **WHEN** `val.h` is modified and `main.c` is run
- **THEN** it is recompiled

### Requirement: Failure leaves the cache usable
A failed compile MUST save no image and MUST NOT run a stale one. A cache directory that cannot be written MUST NOT stop the program from compiling and running.

#### Scenario: Syntax error after a good run
- **GIVEN** `bad.c` was compiled successfully once, then edited to `int main( {`
- **WHEN** the shell runs `./bad.c`
- **THEN** the shell prints the compiler's first error line
- **AND** no program loads

#### Scenario: Read-only cache directory
- **GIVEN** the cache directory is read-only
- **WHEN** the shell runs `./hello.c`
- **THEN** the program compiles and runs
