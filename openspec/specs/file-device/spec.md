# file-device Specification

## Purpose

The file device is an I/O-page port that lets any program run file operations on the mounted root by storing registers and a command, without the shell's syscall stubs.

## Requirements

### Requirement: The I/O page has a file port
The I/O page MUST hold a file port at `$D0C0`–`$D0CF`. Its registers MUST be: command, status (errno), handle, mode, path pointer (2 bytes), buffer pointer (2 bytes), count (2 bytes), directory flag, size (3 bytes) and modification time (4 bytes, read through the buffer on stat). Without a mounted root every command MUST set status `ENOSYS` and change nothing else.

#### Scenario: No root mounted
- **WHEN** a program stores the open command with no root mounted
- **THEN** status reads `ENOSYS` (38)

### Requirement: A command runs at once
A store to the command register MUST run the operation before the next instruction, add no cycles, and leave the CPU registers unchanged. Status MUST read 0 on success and the Linux errno on failure; a failed command MUST leave files, handles and memory unchanged. Commands: open, read, write, close, close-all, readdir, chdir, mkdir, getcwd, remove, rename, stat. An unknown command MUST set status `EINVAL`.

#### Scenario: Read a block into a buffer
- **GIVEN** an open file of 300 bytes at handle 0 and the buffer pointer at `$2000`
- **WHEN** the program stores the read command
- **THEN** count reads 256 and `$2000`–`$20FF` holds the first 256 bytes
- **AND** a second read gives count 44, a third count 0

#### Scenario: Open a file that does not exist
- **WHEN** the program stores the open command with the path of a missing file in read mode
- **THEN** status reads `ENOENT` (2) and no handle is used

### Requirement: Paths and buffers are main memory
The path MUST be a NUL-terminated string in main memory at the path pointer. Read, write, readdir and getcwd MUST move bytes between the file and main memory at the buffer pointer, at most 256 per command, and MUST NOT write `$D000`–`$FFFF`. A write to ROM or I/O addresses MUST be dropped as a CPU store is.

#### Scenario: A buffer aimed at ROM
- **WHEN** a read command's buffer pointer is `$F000`
- **THEN** the bytes are dropped and `$F000`–`$F7FF` is unchanged

### Requirement: The device keeps the filesystem's rules
The port MUST use the same root confinement, handle limit (4), `/dev` streams, and errno values as the syscalls. Closing handle `$FF` MUST close every handle.

#### Scenario: A path outside the root
- **WHEN** open is given `/../etc/passwd`
- **THEN** status reads `EACCES` (13) or resolves inside the root, as the open syscall does
