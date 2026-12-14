# os-filesystem Specification

## Purpose

Gives 6502 code a Linux-style view of one mounted host directory: absolute and relative paths, a current directory, and a small syscall table for files and directories.

## Requirements

### Requirement: The mounted directory is the root
With `go65 -root dir`, `/` MUST be the host directory `dir`. Absolute paths MUST start at `/`. Relative paths MUST start at the current directory. `.` and `..` MUST work, and `..` at `/` MUST stay at `/`. No path, `..` or symlink included, MUST reach a host file outside `dir`.

#### Scenario: Parent of the root stays at the root
- **GIVEN** a shell on a mounted root
- **WHEN** the operator enters `cd ../../..` and then `ls`
- **THEN** the listing shows the root's entries

#### Scenario: A symlink cannot escape the root
- **GIVEN** a mounted root holding a symlink `out` that points outside it
- **WHEN** the operator enters `cat out`
- **THEN** the shell prints an error
- **AND** nothing outside the root is read

### Requirement: The shell ROM exports a syscall jump table
The shell ROM MUST begin with a jump table of syscalls that `/bin` programs can call with JSR: `open`, `read`, `write`, `close`, `readdir`, `chdir`, `mkdir`, `getcwd`, `exec`, `screen`, `load`, and `remove`. Each call MUST take its path from a NUL-terminated string at a zero-page pointer and MUST return with carry clear on success, or with carry set and an error code in A. `include/os.asm` MUST name every entry and its zero-page arguments.

#### Scenario: A program reads a file through the syscalls
- **GIVEN** a mounted root holding `note.txt` with the text `hi`
- **AND** a `/bin` program that opens `note.txt`, reads into the I/O buffer, and prints the bytes with COUT
- **WHEN** the operator runs that program
- **THEN** the screen shows `hi`

### Requirement: Open files are read and written in 256-byte blocks
`open` MUST return a handle for reading, writing (create or truncate), or appending. `read` MUST copy up to 256 bytes into the I/O buffer at `$0400` and report the count, with 0 at end of file. `write` MUST write the given count from `$0400`. `close` MUST release the handle. At least four handles MUST be open at once. All handles MUST close when the shell starts a new command line.

#### Scenario: Read reports end of file
- **GIVEN** an open handle on a 300-byte file
- **WHEN** a program calls `read` three times
- **THEN** the counts are 256, 44, and 0

### Requirement: readdir lists one entry per call
`readdir` on an open directory handle MUST return the next entry's name in the I/O buffer, a directory flag, and its size in three bytes. It MUST report end of directory when there are no more entries. Entries MUST come in name order.

#### Scenario: Directory entries in order
- **GIVEN** a directory holding `b.txt` and `a/`
- **WHEN** a program reads it with `readdir` until the end
- **THEN** it sees `a` (a directory), then `b.txt`, then the end

### Requirement: The current directory lives in the host
`chdir` MUST change the current directory only when the target is a directory inside the root. `getcwd` MUST write the absolute path of the current directory, starting with `/`, as a NUL-terminated string.

#### Scenario: chdir into a file fails
- **GIVEN** a mounted root holding the file `a.txt`
- **WHEN** a program calls `chdir` with `a.txt`
- **THEN** carry is set
- **AND** `getcwd` still returns `/`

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
