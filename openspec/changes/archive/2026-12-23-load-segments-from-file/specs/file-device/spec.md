# Spec Delta

## ADDED Requirements

### Requirement: Seek sets the read position
Command 13 MUST set the read position of the file at the handle register to the 24-bit little-endian value in the size registers, so that the next read starts there. It MUST work for a file open for reading and for `/dev/image`. A position past the end MUST be accepted. A failed seek MUST leave the position unchanged.

#### Scenario: Read from the middle
- **GIVEN** a file of 70,000 bytes open for reading
- **WHEN** a program seeks to 66,000 and reads
- **THEN** the buffer holds the 256 bytes from offset 66,000 on

#### Scenario: Back to the start
- **GIVEN** a file that has been read to its end
- **WHEN** a program seeks to 0 and reads
- **THEN** the buffer holds the first bytes of the file

#### Scenario: Past the end
- **WHEN** a program seeks past the end of a file and reads
- **THEN** status reads 0 after both commands and count reads 0

#### Scenario: Handles that cannot seek
- **WHEN** a program seeks on a closed handle or on a file open for writing
- **THEN** status reads `EBADF` (9)
- **AND** on a directory it reads `EISDIR` (21), and on `/dev/zero` `ESPIPE` (29)

## MODIFIED Requirements

### Requirement: A command runs at once
A store to the command register MUST run the operation before the next instruction, add no cycles, and leave the CPU registers unchanged. Status MUST read 0 on success and the Linux errno on failure; a failed command MUST leave files, handles and memory unchanged. Commands: open, read, write, close, close-all, readdir, chdir, mkdir, getcwd, remove, rename, stat, seek. An unknown command MUST set status `EINVAL`.

#### Scenario: Read a block into a buffer
- **GIVEN** an open file of 300 bytes at handle 0 and the buffer pointer at `$2000`
- **WHEN** the program stores the read command
- **THEN** count reads 256 and `$2000`–`$20FF` holds the first 256 bytes
- **AND** a second read gives count 44, a third count 0

#### Scenario: Open a file that does not exist
- **WHEN** the program stores the open command with the path of a missing file in read mode
- **THEN** status reads `ENOENT` (2) and no handle is used
