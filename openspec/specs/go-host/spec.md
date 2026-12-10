# go-host Specification

## Purpose

Lets a Go process create the same firmware machine as Node and start the resident hex monitor with a minimal launch program.

## Requirements

### Requirement: Go computer loads shared firmware
Creating a Go computer MUST assemble `rom/kernal.asm` and `rom/monitor.asm` into the 64KiB map and MUST load the default `$E000` palette. It MUST NOT require running Node.

#### Scenario: Monitor sits at $F000
- **WHEN** a Go computer is created
- **THEN** memory at `$F000` contains the assembled monitor
- **AND** the RGBA table at `$E000` is initialized

### Requirement: Go launch starts the resident monitor
The `go65` program MUST create the computer, set the program counter to `$F000`, and run until quit. It MUST NOT parse typed lines as monitor commands in the host. The launch file MUST only construct the machine and start that session.

#### Scenario: Process entry
- **WHEN** `go65` starts with a TTY
- **THEN** the resident routine at `$F000` owns the `*` prompt
- **AND** the launch package does not dispatch examine, deposit, or GO from a typed line

### Requirement: Host assembler matches Node encode
The Go assembler MUST honor origin, labels, macros, and documented NMOS mnemonics so `rom/kernal.asm` and `rom/monitor.asm` assemble without a Node assembler.

#### Scenario: Immediate LDA
- **WHEN** Go assembles `* = $0800` then `LDA #$42`
- **THEN** memory `$0800` is `$A9` and `$0801` is `$42`

#### Scenario: Bad source
- **WHEN** Go assembles a sequence it cannot encode
- **THEN** it reports an error
- **AND** memory is unchanged

### Requirement: Firmware-owned session
Keyboard bytes MUST fill `$27` with bit 7 set at `$FD0C`. Monitor commands MUST run in resident firmware. Host GO MUST pause at RDKEY and YIELD the same way as the Node computer.

#### Scenario: RDKEY fill
- **GIVEN** a Go computer waiting at `$FD0C` with `$27` empty
- **WHEN** the host supplies one input byte
- **THEN** `$27` holds that byte with bit 7 set
- **AND** the program counter is not reset
