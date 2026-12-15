## ADDED Requirements

### Requirement: A compiled C program is cached
After a successful compile, the host MUST save the load image in a cache directory outside the mounted root: `$GO65_CACHE`, else `go65` under the user cache directory. A later run of the same source MUST load the saved image without running cc65 unless the image is stale.

#### Scenario: Second run skips the compiler
- **GIVEN** `hello.c` was run once
- **WHEN** the shell runs `./hello.c` again
- **THEN** the program loads and runs
- **AND** cc65 is not run

### Requirement: A changed input makes the image stale
The image MUST be stale, and the host MUST recompile and save again, when the source, a header it included, `go65.h`, `go65.lib`, `go65.cfg`, or a cc65 binary has a modification time after the image's, or when the list of files the build read is missing.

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
