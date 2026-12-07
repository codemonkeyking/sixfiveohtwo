# Spec Delta

## ADDED Requirements

### Requirement: GO runs memory until RTS
The commands `G addr` and `addrG` MUST start execution at `addr` in existing memory. GO MUST NOT copy a typed opcode stream into memory. GO MUST return when that routine executes RTS. After RTS, the monitor MUST restore the program counter to the value it had when GO was entered and print processor state.

#### Scenario: C64-style GO runs a deposited load
- **GIVEN** a reset processor
- **AND** memory $0800 is $A9
- **AND** memory $0801 is $42
- **AND** memory $0802 is $60
- **WHEN** the operator enters `G 800`
- **THEN** the accumulator is $42
- **AND** the program counter is $0000
- **AND** the monitor prints `A=$42 N=0 Z=0 PC=$0000 CYC=8`

#### Scenario: Apple-style GO uses addrG
- **GIVEN** a reset processor
- **AND** memory $0800 is $A9
- **AND** memory $0801 is $00
- **AND** memory $0802 is $60
- **WHEN** the operator enters `800G`
- **THEN** the accumulator is $00
- **AND** the zero flag is set
- **AND** the program counter is $0000

### Requirement: GO returns to the monitor on BRK
When GO fetches BRK (`$00`), it MUST execute BRK, then return to the monitor without restoring the pre-GO program counter. The monitor MUST print processor state and report that BRK stopped execution.

#### Scenario: GO hits BRK after a load
- **GIVEN** a reset processor
- **AND** memory $0800 is $A9
- **AND** memory $0801 is $42
- **AND** memory $0802 is $00
- **WHEN** the operator enters `G 800`
- **THEN** the accumulator is $42
- **AND** the program counter is $0803
- **AND** the cycle total is 9
- **AND** the monitor reports that BRK stopped execution

### Requirement: GO returns to the monitor on an unknown opcode
When GO fetches an opcode that has no instruction, it MUST NOT execute that byte. The program counter MUST remain on that address. Earlier instructions in the same GO MUST stand. The monitor MUST print processor state and report the unimplemented opcode.

#### Scenario: GO hits unimplemented NOP encoding
- **GIVEN** a reset processor
- **AND** memory $0800 is $A9
- **AND** memory $0801 is $42
- **AND** memory $0802 is $EA
- **WHEN** the operator enters `G 800`
- **THEN** the accumulator is $42
- **AND** the program counter is $0802
- **AND** the cycle total is 2
- **AND** the monitor reports unimplemented opcode $EA

### Requirement: Incomplete GO is rejected
A `G` line without an address, or an `addrG` line whose address is missing, MUST be rejected. Memory and registers MUST be unchanged.

#### Scenario: G without an address
- **GIVEN** a reset processor
- **WHEN** the operator enters `G`
- **THEN** the monitor reports an error
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

## MODIFIED Requirements

### Requirement: A bad command leaves state unchanged
A line that is not a valid examine, range dump, deposit, register, GO, or quit command MUST be rejected. The processor and memory MUST be unchanged. The error MUST be reported without printing a dump or a register line as if the command succeeded.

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
