# Spec Delta

## MODIFIED Requirements

### Requirement: The mounted directory is the root
With `six -root dir`, `/` MUST be the host directory `dir`. Absolute paths MUST start at `/`. Relative paths MUST start at the current directory. `.` and `..` MUST work, and `..` at `/` MUST stay at `/`. No path, `..` or symlink included, MUST reach a host file outside `dir`, except that an `.asm` file in `dir` MAY `.include` files in the system include directory (`include/`, or `$SIX_INCLUDE`). An include of any other file outside `dir` MUST fail. For a `.c` file `..` in an include MUST stop at the root, and an include that is a symlink out of it MUST be reported as outside the mounted root before anything of it is read.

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
- **GIVEN** a mounted root holding `main.c` that includes `"link.h"`, a symlink to a file outside
- **WHEN** the operator enters `./main.c`
- **THEN** the shell prints that `link.h` is outside the mounted root
- **AND** nothing from that file is printed or loaded
