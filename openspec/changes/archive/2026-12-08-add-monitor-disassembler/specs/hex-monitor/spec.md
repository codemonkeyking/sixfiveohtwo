# Spec Delta

## ADDED Requirements

### Requirement: D lists one instruction
The command `D addr` MUST print one instruction starting at `addr`. The line MUST show the address, the instruction bytes, and the mnemonic with operand in assembler form. The listing MUST NOT execute the instruction or change registers, flags, the program counter, or the cycle total. An optional `$` prefix on the address MUST be accepted.

#### Scenario: List immediate LDA
- **GIVEN** a reset processor
- **AND** memory $0800 is $A9
- **AND** memory $0801 is $42
- **WHEN** the operator enters `D 800`
- **THEN** the monitor prints `$0800: A9 42     LDA #$42`
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

### Requirement: D lists a range of instructions
A line of the form `D start.end` MUST list every instruction whose start address lies from `start` through `end` inclusive, wrapping at 16 bits. Each printed row MUST begin with that start address. A later instruction MAY read operand bytes past `end`.

#### Scenario: List three deposited bytes as two instructions
- **GIVEN** a reset processor
- **AND** memory $0800 is $A9
- **AND** memory $0801 is $42
- **AND** memory $0802 is $60
- **WHEN** the operator enters `D 800.802`
- **THEN** the monitor prints `$0800: A9 42     LDA #$42`
- **AND** the monitor prints `$0802: 60        RTS`

#### Scenario: A listing wraps the address space
- **GIVEN** a reset processor
- **AND** memory $FFFF holds $EA
- **AND** memory $0000 holds $60
- **WHEN** the operator enters `D FFFF.0000`
- **THEN** the monitor prints `$FFFF: EA        NOP`
- **AND** the monitor prints `$0000: 60        RTS`

### Requirement: D lists an unknown opcode as data
When the byte at an instruction start has no implemented instruction, that row MUST print `.BYTE` and the hex byte. The listing MUST NOT execute that byte. The next row MUST start at the following address.

#### Scenario: Unknown $02 in a listing
- **GIVEN** a reset processor
- **AND** memory $0800 is $A9
- **AND** memory $0801 is $42
- **AND** memory $0802 is $02
- **AND** memory $0803 is $60
- **WHEN** the operator enters `D 800.803`
- **THEN** the monitor prints `$0800: A9 42     LDA #$42`
- **AND** the monitor prints `$0802: 02        .BYTE $02`
- **AND** the monitor prints `$0803: 60        RTS`
- **AND** the accumulator remains $00

### Requirement: Incomplete D is rejected
A `D` line without an address MUST be rejected. Memory and registers MUST be unchanged.

#### Scenario: D without an address
- **GIVEN** a reset processor
- **WHEN** the operator enters `D`
- **THEN** the monitor reports an error
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

## MODIFIED Requirements

### Requirement: A bad command leaves state unchanged
A line that is not a valid examine, range dump, deposit, register, GO, save, load, disassemble, or quit command MUST be rejected. The processor and memory MUST be unchanged. The error MUST be reported without printing a dump, a listing, or a register line as if the command succeeded.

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

### Requirement: Monitor text is written through COUT
Dump lines, listing lines, the register line, and command errors MUST be written by calling `$FDED`.

#### Scenario: A one-byte dump is on the text page
- **GIVEN** a reset processor
- **AND** memory `$0010` holds `$42`
- **WHEN** the operator enters `10`
- **THEN** the glyph plane contains the text `$0010: 42`
