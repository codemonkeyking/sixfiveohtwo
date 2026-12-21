# Spec Delta

## MODIFIED Requirements

### Requirement: The shell ROM exports a syscall jump table
The shell ROM MUST begin with a jump table of syscalls that `/bin` programs can call with JSR: `open`, `read`, `write`, `close`, `readdir`, `chdir`, `mkdir`, `getcwd`, `exec`, `screen`, `load`, `remove`, and `rename`. Each call MUST take its path from a NUL-terminated string at a zero-page pointer and MUST return with carry clear on success, or with carry set and an error code in A. `include/os.asm` MUST name every entry and its zero-page arguments. The file calls (`open`, `read`, `write`, `close`, `readdir`, `chdir`, `mkdir`, `getcwd`, `remove`, `rename`, `stat`) MUST run through the file device and keep their zero-page arguments, buffers and error codes; `exec`, `load`, `screen` and `queue` MUST still be served by the host through a request code.

#### Scenario: A program reads a file through the syscalls
- **GIVEN** a mounted root holding `note.txt` with the text `hi`
- **AND** a `/bin` program that opens `note.txt`, reads into the I/O buffer, and prints the bytes with COUT
- **WHEN** the operator runs that program
- **THEN** the screen shows `hi`

#### Scenario: An existing program runs unchanged
- **GIVEN** a program built before this change that writes a file with `open`, `write` and `close`
- **WHEN** it runs under the shell
- **THEN** the file holds the same bytes and every call returns the same error code as before
