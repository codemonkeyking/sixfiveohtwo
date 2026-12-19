## MODIFIED Requirements

### Requirement: The shell ROM exports a syscall jump table
The shell ROM MUST begin with a jump table of syscalls that `/bin` programs can call with JSR: `open`, `read`, `write`, `close`, `readdir`, `chdir`, `mkdir`, `getcwd`, `exec`, `screen`, `load`, `remove`, and `rename`. Each call MUST take its path from a NUL-terminated string at a zero-page pointer and MUST return with carry clear on success, or with carry set and an error code in A. `include/os.asm` MUST name every entry and its zero-page arguments.

#### Scenario: A program reads a file through the syscalls
- **GIVEN** a mounted root holding `note.txt` with the text `hi`
- **AND** a `/bin` program that opens `note.txt`, reads into the I/O buffer, and prints the bytes with COUT
- **WHEN** the operator runs that program
- **THEN** the screen shows `hi`

## ADDED Requirements

### Requirement: rename moves one file or directory
The `rename` syscall MUST move the file or directory named at the path pointer to the NUL-terminated path in the I/O buffer. Both paths MUST resolve from the current directory inside the mounted root. When the destination is an existing directory, the source MUST move into it and keep its last name. When the destination is an existing file, a file source MUST replace it.

#### Scenario: A program renames a file
- **GIVEN** a root holding `a.txt` with the text `hi`
- **WHEN** a `/bin` program calls `rename` with `a.txt` at the path pointer and `b.txt` in the I/O buffer
- **THEN** carry is clear, `a.txt` no longer exists, and `b.txt` holds `hi`

#### Scenario: rename moves into a directory
- **GIVEN** a root holding `a.txt` and the directory `docs`
- **WHEN** a program calls `rename` with `a.txt` and `docs`
- **THEN** carry is clear and `docs/a.txt` exists

### Requirement: rename fails without changing anything
`rename` MUST fail and leave both paths unchanged when the source is missing (`ENOENT`), when a directory would replace a file (`EISDIR`), when either path is outside the root or under `/dev` (`EACCES`), or when a directory would move into itself (`EACCES`).

#### Scenario: rename reports a missing source
- **WHEN** a program calls `rename` with `nope` and `b.txt`
- **THEN** carry is set, A holds `ENOENT`, and `b.txt` is not created

#### Scenario: rename refuses a path outside the root
- **GIVEN** a root holding `a.txt`
- **WHEN** a program calls `rename` with `a.txt` and `/dev/x`
- **THEN** carry is set, A holds `EACCES`, and `a.txt` still exists

#### Scenario: rename refuses to move a directory into itself
- **GIVEN** a root holding the directory `docs`
- **WHEN** a program calls `rename` with `docs` and `docs/sub`
- **THEN** carry is set, A holds `EACCES`, and `docs` is unchanged
