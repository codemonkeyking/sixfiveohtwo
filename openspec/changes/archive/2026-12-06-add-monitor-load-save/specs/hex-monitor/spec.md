# Spec Delta

## ADDED Requirements

### Requirement: Save writes a memory range to a file
The command `S start.end path` MUST write every byte from `start` through `end` inclusive to the local file at `path`, wrapping at 16 bits. The file MUST contain those bytes in order, with no header and no hex encoding. Save MUST overwrite an existing file. Save MUST NOT change the accumulator, flags, program counter, cycle total, or memory.

#### Scenario: Save a short range
- **GIVEN** a reset processor
- **AND** memory $0800 is $A9
- **AND** memory $0801 is $42
- **WHEN** the operator enters `S 800.801 image.bin`
- **THEN** the file `image.bin` contains the bytes $A9 $42
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

#### Scenario: Save wraps the address space
- **GIVEN** a reset processor
- **AND** memory $FFFF holds $AA
- **AND** memory $0000 holds $BB
- **WHEN** the operator enters `S FFFF.0000 wrap.bin`
- **THEN** the file `wrap.bin` contains the bytes $AA $BB

### Requirement: Load writes a file into memory at an address
The command `L addr path` MUST read the local file at `path` as raw bytes and write each byte into memory in order, starting at `addr`, wrapping at 16 bits. Load MUST NOT change the accumulator, flags, program counter, or cycle total. A file with no bytes MUST be rejected without writing memory.

#### Scenario: Load at an address
- **GIVEN** a reset processor
- **AND** the file `image.bin` contains the bytes $A9 $42
- **WHEN** the operator enters `L 800 image.bin`
- **THEN** memory $0800 is $A9
- **AND** memory $0801 is $42
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

#### Scenario: Load wraps the address space
- **GIVEN** a reset processor
- **AND** the file `wrap.bin` contains the bytes $AA $BB
- **WHEN** the operator enters `L FFFF wrap.bin`
- **THEN** memory $FFFF is $AA
- **AND** memory $0000 is $BB

### Requirement: Incomplete save or load is rejected
A `S` or `L` line that is missing a range, a start address, or a path MUST be rejected. Memory and registers MUST be unchanged.

#### Scenario: S without a path
- **GIVEN** a reset processor
- **WHEN** the operator enters `S 800.801`
- **THEN** the monitor reports an error
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

#### Scenario: L without a path
- **GIVEN** a reset processor
- **WHEN** the operator enters `L 800`
- **THEN** the monitor reports an error
- **AND** memory $0800 remains $00

### Requirement: A failed file operation leaves state unchanged
When the host cannot read or write the named file, the monitor MUST report an error. Processor registers and memory MUST be unchanged.

#### Scenario: Load of a missing file
- **GIVEN** a reset processor
- **AND** the file `missing.bin` does not exist
- **WHEN** the operator enters `L 800 missing.bin`
- **THEN** the monitor reports an error
- **AND** memory $0800 remains $00
- **AND** the accumulator remains $00

## MODIFIED Requirements

### Requirement: A bad command leaves state unchanged
A line that is not a valid examine, range dump, deposit, register, GO, save, load, or quit command MUST be rejected. The processor and memory MUST be unchanged. The error MUST be reported without printing a dump or a register line as if the command succeeded.

#### Scenario: Unknown command
- **GIVEN** memory $0010 holds $00
- **WHEN** the operator enters `M 10`
- **THEN** the monitor reports an error
- **AND** memory $0010 remains $00

#### Scenario: Incomplete deposit
- **GIVEN** a reset processor
- **WHEN** the operator enters `800:`
- **THEN** the monitor reports an error
- **AND** memory $0800 remains $00
