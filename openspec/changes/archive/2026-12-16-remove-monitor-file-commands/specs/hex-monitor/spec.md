# Spec Delta

## ADDED Requirements

### Requirement: The monitor has no file commands
A line that begins with `A `, `RUN`, `L`, or `S` followed by a path or range MUST be rejected as an invalid command. It MUST NOT read or write a host file, and memory and registers MUST be unchanged.

#### Scenario: Former file commands are rejected
- **GIVEN** a monitor session and a file `hello.asm`
- **WHEN** the operator enters `A hello.asm`, `RUN hello.asm`, `L hello.asm`, or `S 800.8FF out.bin`
- **THEN** the monitor prints `invalid command: ` and the line
- **AND** memory is unchanged and `out.bin` does not exist

#### Scenario: Bare A still examines
- **WHEN** the operator enters `A`
- **THEN** the monitor dumps the byte at `$000A`

## MODIFIED Requirements

### Requirement: A bad command leaves state unchanged
A line that is not a valid examine, range dump, deposit, register, GO, disassemble, or quit command MUST be rejected. The processor and memory MUST be unchanged. The error MUST be reported without printing a dump, a listing, or a register line as if the command succeeded.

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

## REMOVED Requirements

### Requirement: Save writes a memory range to a file
**Reason**: The monitor no longer loads or saves files.
**Migration**: Use the OS shell: `mon path` loads a file and enters the monitor.

### Requirement: Load writes a file into memory at an address
**Reason**: The monitor no longer loads or saves files.
**Migration**: Use the OS shell: `mon path` loads a file and enters the monitor.

### Requirement: Incomplete save or load is rejected
**Reason**: The monitor no longer loads or saves files.
**Migration**: Use the OS shell: `mon path` loads a file and enters the monitor.

### Requirement: A failed file operation leaves state unchanged
**Reason**: The monitor no longer loads or saves files.
**Migration**: Use the OS shell: `mon path` loads a file and enters the monitor.

### Requirement: A assembles a file into memory
**Reason**: The monitor no longer assembles or runs files.
**Migration**: Use `go65 file.asm`, or `./file.asm` in the shell.

### Requirement: A failed assembly leaves memory unchanged
**Reason**: The monitor no longer assembles or runs files.
**Migration**: Use `go65 file.asm`, or `./file.asm` in the shell.

### Requirement: RUN assembles and runs a file
**Reason**: The monitor no longer assembles or runs files.
**Migration**: Use `go65 file.asm`, or `./file.asm` in the shell.

### Requirement: Incomplete A or RUN is rejected
**Reason**: The monitor no longer assembles or runs files.
**Migration**: Use `go65 file.asm`, or `./file.asm` in the shell.

### Requirement: RUN returns on a fresh line in the monitor text color
**Reason**: The monitor no longer assembles or runs files.
**Migration**: Use `go65 file.asm`, or `./file.asm` in the shell.

### Requirement: RUN restores the palette
**Reason**: The monitor no longer assembles or runs files.
**Migration**: Use `go65 file.asm`, or `./file.asm` in the shell.

