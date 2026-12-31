# c-toolchain Specification

## Purpose

Build a pinned cc65 toolchain for this repo and turn a C source file into a 6502 load image that the simulator can run.

## Requirements

### Requirement: A C file compiles to a load image
With `-build host` the host MUST build a `.c` file with `/bin/cpp`, `/bin/mcc`, `/bin/asm` and `/lib/mcc` of the mounted root, in a machine and a temporary directory of their own. The result MUST be the load image that `cc` would make. The files beside the source MUST NOT change. A source or an include outside the root MUST be an error. An error MUST be reported as the first line that the tools print, with the source's name as in its directory, and nothing MUST load.

#### Scenario: Compile hello
- **WHEN** `examples/hello.c` is compiled
- **THEN** the image starts with bytes `00 0A`

#### Scenario: Syntax error
- **GIVEN** `bad.c` holds `int main( {`
- **WHEN** the shell runs `./bad.c`
- **THEN** the shell prints `./bad.c: bad.c:1: ` and the error
- **AND** the prompt returns with memory unchanged

#### Scenario: A root without the compiler
- **GIVEN** a root without `/bin/mcc`
- **WHEN** the shell runs `./hello.c`
- **THEN** the shell prints `./hello.c: no C compiler: /bin/mcc is missing`

### Requirement: A compiled C program is cached
After a successful compile, the host MUST save the load image in a cache directory outside the mounted root: `$SIX_CACHE`, else `six` under the user cache directory. A later run of the same source MUST load the saved image without building it, unless one of its inputs has changed.

#### Scenario: Second run skips the compiler
- **GIVEN** `hello.c` was run once
- **WHEN** the shell runs `./hello.c` again
- **THEN** the program loads and runs
- **AND** no tool is run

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

### Requirement: A cached image is used only for its inputs
A saved image MUST be used only when the tools, every file of `/lib/mcc`, the source and every quoted include, direct or not, have the content they had when it was built. Modification times MUST NOT matter.

#### Scenario: Edited header
- **GIVEN** `main.c` includes `"val.h"` and is cached
- **WHEN** `val.h` is changed, whatever time it has, and `main.c` is run
- **THEN** it is built again and the saved image is replaced

### Requirement: The tools build themselves
`examples/bin` MUST hold the images of `mcc`, `mcg65`, `cpp`, `asm`, `cc`, `run` and `make`. Built from their sources in the repository with these images, each MUST come out the same, byte for byte. `make tools` MUST bring the images up to date after a change.

#### Scenario: A change to the compiler
- **GIVEN** an edit to `examples/src/mcc/gen.c` that changes the code it writes
- **WHEN** the tests run
- **THEN** they fail and name `make tools`
- **AND** they pass after `make tools`

### Requirement: The host names a missing second half
With `-build host`, a root that has `/bin/mcc` but not `/bin/mcg65` MUST be refused with a message that names the missing file.

#### Scenario: No mcg65 in the root
- **GIVEN** a root without `/bin/mcg65`
- **WHEN** the operator runs `./hello.c` with `-build host`
- **THEN** the shell prints `./hello.c: no C compiler: /bin/mcg65 is missing`
