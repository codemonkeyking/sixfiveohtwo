# Spec Delta

## MODIFIED Requirements

### Requirement: The mounted directory is the root
With `six -root dir`, `/` MUST be the host directory `dir`. Absolute paths MUST start at `/`. Relative paths MUST start at the current directory. `.` and `..` MUST work, and `..` at `/` MUST stay at `/`. No path, `..` or symlink included, MUST reach a host file outside `dir`, except that an `.asm` file in `dir` MAY `.include` files in the system include directory (`include/`, or `$SIX_INCLUDE`). An include of any other file outside `dir` MUST fail.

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

### Requirement: The shell ROM exports a syscall jump table
The shell ROM MUST begin with a jump table of syscalls that `/bin` programs can call with JSR: `open`, `read`, `write`, `close`, `readdir`, `chdir`, `mkdir`, `getcwd`, `exec`, `screen`, `load`, `remove`, and `rename`. Each call MUST take its path from a NUL-terminated string at a zero-page pointer and MUST return with carry clear on success, or with carry set and an error code in A. `include/os.asm` MUST name every entry and its zero-page arguments.

#### Scenario: A program reads a file through the syscalls
- **GIVEN** a mounted root holding `note.txt` with the text `hi`
- **AND** a `/bin` program that opens `note.txt`, reads into the I/O buffer, and prints the bytes with COUT
- **WHEN** the operator runs that program
- **THEN** the screen shows `hi`

#### Scenario: An existing program runs unchanged
- **GIVEN** a program built before this change that writes a file with `open`, `write` and `close`
- **WHEN** it runs under the shell
- **THEN** the file holds the same bytes and every call returns the same error code as before

## ADDED Requirements

### Requirement: A C include stays in the root
For a `.c` file `..` in an include MUST stop at the root, and an include that is a symlink out of it MUST be reported as outside the mounted root before anything of it is read.

#### Scenario: Parents of the root in an include
- **GIVEN** a mounted root holding `x.h` and a `main.c` that includes `"../../x.h"`
- **WHEN** the operator enters `./main.c`
- **THEN** the include reads `/x.h`

### Requirement: The file calls use the file device
The file calls (`open`, `read`, `write`, `close`, `readdir`, `chdir`, `mkdir`, `getcwd`, `remove`, `rename`, `stat`) MUST run through the file device and keep their zero-page arguments, buffers and error codes.

#### Scenario: A file is opened
- **WHEN** a program calls `open` with the path of a file
- **THEN** the call goes through the file device
- **AND** it returns with carry clear

### Requirement: The host serves the calls that start programs
`exec`, `load`, `screen` and `queue` MUST still be served by the host through a request code.

#### Scenario: A program is loaded
- **WHEN** a program calls `load`
- **THEN** the host gets the request code of `load`
