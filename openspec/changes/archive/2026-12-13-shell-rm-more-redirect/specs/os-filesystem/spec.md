## ADDED Requirements

### Requirement: remove deletes one file
The `remove` syscall MUST delete the file named at the path pointer, resolved from the current directory inside the mounted root. A directory MUST fail with `EISDIR` and stay. A missing file MUST fail with `ENOENT`. A path outside the root MUST fail with `EACCES`.

#### Scenario: A program removes a file
- **GIVEN** a root holding `tmp.txt`
- **WHEN** a `/bin` program calls `remove` with the path `tmp.txt`
- **THEN** carry is clear and the host file `tmp.txt` no longer exists

#### Scenario: remove refuses a directory
- **GIVEN** a root holding the directory `bin`
- **WHEN** a program calls `remove` with the path `bin`
- **THEN** carry is set, A holds `EISDIR`, and `bin` still exists

## MODIFIED Requirements

### Requirement: The shell ROM exports a syscall jump table
The shell ROM MUST begin with a jump table of syscalls that `/bin` programs can call with JSR: `open`, `read`, `write`, `close`, `readdir`, `chdir`, `mkdir`, `getcwd`, `exec`, `screen`, `load`, and `remove`. Each call MUST take its path from a NUL-terminated string at a zero-page pointer and MUST return with carry clear on success, or with carry set and an error code in A. `include/os.asm` MUST name every entry and its zero-page arguments.

#### Scenario: A program reads a file through the syscalls
- **GIVEN** a mounted root holding `note.txt` with the text `hi`
- **AND** a `/bin` program that opens `note.txt`, reads into the I/O buffer, and prints the bytes with COUT
- **WHEN** the operator runs that program
- **THEN** the screen shows `hi`
