# Spec Delta

## MODIFIED Requirements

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

#### Scenario: GO runs a deposited absolute load
- **GIVEN** a reset processor
- **AND** memory $2000 is $42
- **AND** memory $0800 is $AD
- **AND** memory $0801 is $00
- **AND** memory $0802 is $20
- **AND** memory $0803 is $60
- **WHEN** the operator enters `G 800`
- **THEN** the accumulator is $42
- **AND** the program counter is $0000
- **AND** the cycle total is 10
