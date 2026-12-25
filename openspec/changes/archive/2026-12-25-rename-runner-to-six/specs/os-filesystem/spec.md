# Spec Delta

## MODIFIED Requirements

### Requirement: The mounted directory is the root
With `six -root dir`, `/` MUST be the host directory `dir`. Absolute paths MUST start at `/`. Relative paths MUST start at the current directory. `.` and `..` MUST work, and `..` at `/` MUST stay at `/`. No path, `..` or symlink included, MUST reach a host file outside `dir`, except that an `.asm` file in `dir` MAY `.include` files in the system include directory (`include/`, or `$SIX_INCLUDE`), and a `.c` file in `dir` MAY `#include` the cc65 and `six` headers. An include of any other file outside `dir` MUST fail. cc65 itself opens a `#include` before the host can check it, so for a `.c` file the host MUST discard everything the build produced, its error text included, and report only that the include is outside the mounted root (ADR 0083).

#### Scenario: Parent of the root stays at the root
- **GIVEN** a shell on a mounted root
- **WHEN** the operator enters `cd ../../..` and then `ls`
- **THEN** the listing shows the root's entries

#### Scenario: A symlink cannot escape the root
- **GIVEN** a mounted root holding a symlink `out` that points outside it
- **WHEN** the operator enters `cat out`
- **THEN** the shell prints an error
- **AND** nothing outside the root is read

#### Scenario: A C include cannot escape the root
- **GIVEN** a mounted root holding `main.c` that includes `"../secret.h"`
- **WHEN** the operator enters `./main.c`
- **THEN** the shell prints that the `#include` is outside the mounted root
- **AND** nothing from `secret.h` is printed or loaded
