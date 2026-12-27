# Spec Delta

## MODIFIED Requirements

### Requirement: Paths and buffers are main memory
The path MUST be a NUL-terminated string in main memory at the path pointer. Read, write, readdir and getcwd MUST move bytes between the file and main memory at the buffer pointer, at most 256 per command. At `$D000`–`$FFFF` they MUST read what a load reads, and write what a store writes: the RAM under the ROM while its write switch is on, and nothing otherwise. A write to I/O addresses MUST be dropped.

#### Scenario: A buffer aimed at ROM
- **WHEN** a read command's buffer pointer is `$F000`
- **THEN** the bytes are dropped and `$F000`–`$F7FF` is unchanged

#### Scenario: A buffer in the RAM under the ROM
- **GIVEN** a store to `$080B`
- **WHEN** a read command's buffer pointer is `$F000`
- **THEN** the bytes are there while loads read the RAM
