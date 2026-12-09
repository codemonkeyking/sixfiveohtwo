# Spec Delta

## ADDED Requirements

### Requirement: A colon mnemonic deposits one instruction
A line of the form `address: instruction` whose payload is one documented NMOS instruction MUST write that instruction’s bytes at `address`, wrapping at 16 bits, and MUST NOT execute them. Immediate and address operands MUST be hex; an optional `$` prefix MUST be accepted. `#01` MUST encode as `$A9 $01`. Hex byte deposits MUST still write parsed bytes and MUST NOT assemble or enter line-entry.

#### Scenario: Immediate LDA without dollar
- **GIVEN** a reset processor
- **WHEN** the operator enters `800: LDA #01`
- **THEN** memory $0800 is $A9
- **AND** memory $0801 is $01
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

#### Scenario: Immediate LDA with dollar
- **GIVEN** a reset processor
- **WHEN** the operator enters `800: LDA #$00`
- **THEN** memory $0800 is $A9
- **AND** memory $0801 is $00

#### Scenario: Hex deposit is unchanged
- **GIVEN** a reset processor
- **WHEN** the operator enters `800: A9 42`
- **THEN** memory $0800 is $A9
- **AND** memory $0801 is $42
- **AND** the accumulator remains $00
- **AND** the cycle total remains 0

### Requirement: Assemble echoes bytes and opens line-entry
After a successful assemble, the monitor MUST print `$addr: ` and the instruction bytes, then `$next: ` with no `*` prompt, where `next` is the address after those bytes, wrapping at 16 bits. It MUST then wait for a line whose payload is deposited at `next`.

#### Scenario: LDA #$42 opens the next address
- **GIVEN** a reset processor
- **WHEN** the operator enters `800: LDA #$42`
- **THEN** memory $0800 is $A9
- **AND** memory $0801 is $42
- **AND** the monitor prints `$0800: A9 42`
- **AND** the monitor prints `$0802: `

#### Scenario: The next line assembles at the continued address
- **GIVEN** a reset processor
- **AND** the operator entered `800: LDA #$42`
- **WHEN** the operator enters `RTS`
- **THEN** memory $0802 is $60
- **AND** the monitor prints `$0802: 60`
- **AND** the monitor prints `$0803: `

### Requirement: Empty line leaves assemble line-entry
An empty line while line-entry is open MUST close line-entry, MUST NOT write memory, and MUST return to the `*` prompt.

#### Scenario: Return with no payload
- **GIVEN** a reset processor
- **AND** the operator entered `800: LDA #$42`
- **WHEN** the operator enters an empty line
- **THEN** memory $0802 remains $00
- **AND** the monitor is at the `*` prompt

### Requirement: A bad assemble deposit is rejected
A mnemonic with no address while line-entry is closed, a payload that is not one documented instruction, or an instruction the assembler cannot encode MUST be rejected. Memory and registers MUST be unchanged. The error MUST be reported without printing a listing as if the command succeeded. If line-entry was open, it MUST close and return to `*`.

#### Scenario: Mnemonic without an address
- **GIVEN** a reset processor
- **WHEN** the operator enters `LDA #01`
- **THEN** the monitor reports an error
- **AND** memory $0800 remains $00
- **AND** the accumulator remains $00

#### Scenario: Unknown mnemonic
- **GIVEN** a reset processor
- **WHEN** the operator enters `800: ZZZ`
- **THEN** the monitor reports an error
- **AND** memory $0800 remains $00

#### Scenario: Bad continue closes line-entry
- **GIVEN** a reset processor
- **AND** the operator entered `800: LDA #$42`
- **WHEN** the operator enters `ZZZ`
- **THEN** the monitor reports an error
- **AND** memory $0802 remains $00
