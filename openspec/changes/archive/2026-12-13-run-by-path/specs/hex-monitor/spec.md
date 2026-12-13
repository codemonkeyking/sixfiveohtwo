## MODIFIED Requirements

### Requirement: Save writes a memory range to a file
The command `S start.end path` MUST write a load image to the local file at `path`: `start` as two little-endian bytes, then every byte from `start` through `end` inclusive, wrapping at 16 bits. This is the binary format the OS shell and `mon path` load. Save MUST overwrite an existing file. Save MUST NOT change the accumulator, flags, program counter, cycle total, or memory.

#### Scenario: Save a short range
- **GIVEN** a reset processor
- **AND** memory $0800 is $A9
- **AND** memory $0801 is $42
- **WHEN** the operator enters `S 800.801 image.bin`
- **THEN** the file `image.bin` contains the bytes $00 $08 $A9 $42
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

#### Scenario: Save wraps the address space
- **GIVEN** a reset processor
- **AND** memory $FFFF holds $AA
- **AND** memory $0000 holds $BB
- **WHEN** the operator enters `S FFFF.0000 wrap.bin`
- **THEN** the file `wrap.bin` contains the bytes $FF $FF $AA $BB

### Requirement: Load writes a file into memory at an address
The command `L path` MUST load a load image from the local file at `path` at the address in its first two bytes and print that address as `$XXXX`. `L addr path` MUST load it at `addr` instead. Load MUST NOT change the accumulator, flags, program counter, or cycle total. An image that would write any byte from `$D000` through `$FFFF`, wrapping included, MUST be rejected without writing memory.

#### Scenario: Load at the saved address
- **GIVEN** a reset processor
- **AND** the file `image.bin` contains the bytes $00 $08 $A9 $42
- **WHEN** the operator enters `L image.bin`
- **THEN** memory $0800 is $A9
- **AND** memory $0801 is $42
- **AND** the monitor output is `$0800`
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

#### Scenario: Load at an address
- **GIVEN** a reset processor
- **AND** the file `image.bin` contains the bytes $00 $08 $A9 $42
- **WHEN** the operator enters `L 900 image.bin`
- **THEN** memory $0900 is $A9
- **AND** memory $0800 remains $00

#### Scenario: Load wraps the address space
- **GIVEN** a reset processor
- **AND** the file `wrap.bin` contains the bytes $FF $FF $AA $BB
- **WHEN** the operator enters `L wrap.bin`
- **THEN** the monitor reports `load writes firmware at $FFFF`

### Requirement: Incomplete save or load is rejected
A `S` line that is missing a range or a path MUST be rejected, and so MUST an `L` line with no argument or a file too short to hold a load address and one byte. Memory and registers MUST be unchanged.

#### Scenario: S without a path
- **GIVEN** a reset processor
- **WHEN** the operator enters `S 800.801`
- **THEN** the monitor reports an error
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

#### Scenario: L without a path
- **GIVEN** a reset processor
- **WHEN** the operator enters `L`
- **THEN** the monitor reports an error
- **AND** memory $0800 remains $00

#### Scenario: L of a file without a load address
- **GIVEN** a reset processor
- **AND** the file `raw.bin` contains the bytes $A9 $42
- **WHEN** the operator enters `L raw.bin`
- **THEN** the monitor reports `not a load image: raw.bin`
- **AND** memory $0800 remains $00
