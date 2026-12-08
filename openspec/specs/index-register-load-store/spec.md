# index-register-load-store Specification

## Purpose

Gives the processor X and Y so programs can load and store those registers in immediate, zero-page, and absolute modes.

## Requirements

### Requirement: A reset processor has X and Y clear
A newly created processor MUST report index registers X and Y as `$00`.

#### Scenario: Reset indexes
- **WHEN** a processor is created
- **THEN** X is $00
- **AND** Y is $00

### Requirement: LDX immediate loads X
`LDX` immediate (`$A2`) MUST be two bytes. It MUST copy the operand into X, set N from bit 7, set Z when the value is zero, and advance the program counter by 2.

#### Scenario: Load $80
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A2 $80`
- **THEN** X is $80
- **AND** the negative flag is set
- **AND** the zero flag is clear
- **AND** the program counter is $0002

#### Scenario: Load zero
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A2 $00`
- **THEN** X is $00
- **AND** the zero flag is set
- **AND** the negative flag is clear

### Requirement: LDY immediate loads Y
`LDY` immediate (`$A0`) MUST be two bytes. It MUST copy the operand into Y, set N from bit 7, set Z when the value is zero, and advance the program counter by 2.

#### Scenario: Load $42
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A0 $42`
- **THEN** Y is $42
- **AND** the negative flag is clear
- **AND** the zero flag is clear
- **AND** the program counter is $0002

### Requirement: LDX zero page loads X from memory
`LDX` zero page (`$A6`) MUST be two bytes. It MUST copy the zero-page byte into X, set N and Z from that value, leave that memory byte unchanged, and advance the program counter by 2.

#### Scenario: Load from $0010
- **GIVEN** memory $0010 is $7F
- **WHEN** the processor executes `$A6 $10`
- **THEN** X is $7F
- **AND** memory $0010 is $7F
- **AND** the program counter is $0002

### Requirement: LDY zero page loads Y from memory
`LDY` zero page (`$A4`) MUST be two bytes. It MUST copy the zero-page byte into Y, set N and Z from that value, leave that memory byte unchanged, and advance the program counter by 2.

#### Scenario: Load from $00FF
- **GIVEN** memory $00FF is $00
- **WHEN** the processor executes `$A4 $FF`
- **THEN** Y is $00
- **AND** the zero flag is set
- **AND** memory $00FF is $00

### Requirement: STX zero page writes X
`STX` zero page (`$86`) MUST be two bytes. It MUST write X to the zero-page address, MUST NOT change X, N, or Z, and MUST advance the program counter by 2.

#### Scenario: Store to $0010
- **GIVEN** X is $42
- **AND** N is clear
- **AND** Z is clear
- **WHEN** the processor executes `$86 $10`
- **THEN** memory $0010 is $42
- **AND** X is $42
- **AND** the negative flag is clear
- **AND** the zero flag is clear

### Requirement: STY zero page writes Y
`STY` zero page (`$84`) MUST be two bytes. It MUST write Y to the zero-page address, MUST NOT change Y, N, or Z, and MUST advance the program counter by 2.

#### Scenario: Store to $0020
- **GIVEN** Y is $99
- **WHEN** the processor executes `$84 $20`
- **THEN** memory $0020 is $99
- **AND** Y is $99

### Requirement: LDX absolute loads X from memory
`LDX` absolute (`$AE`) MUST be three bytes: opcode, address low, address high. It MUST load that memory byte into X, set N and Z from that value, leave that memory byte unchanged, and advance the program counter by 3.

#### Scenario: Load from $2000
- **GIVEN** memory $2000 is $80
- **WHEN** the processor executes `$AE $00 $20`
- **THEN** X is $80
- **AND** the negative flag is set
- **AND** memory $2000 is $80
- **AND** the program counter is $0003

### Requirement: LDY absolute loads Y from memory
`LDY` absolute (`$AC`) MUST be three bytes: opcode, address low, address high. It MUST load that memory byte into Y, set N and Z from that value, leave that memory byte unchanged, and advance the program counter by 3.

#### Scenario: Load from $2000
- **GIVEN** memory $2000 is $01
- **WHEN** the processor executes `$AC $00 $20`
- **THEN** Y is $01
- **AND** the program counter is $0003

### Requirement: STX absolute writes X
`STX` absolute (`$8E`) MUST be three bytes: opcode, address low, address high. It MUST write X to that address, MUST NOT change X, N, or Z, and MUST advance the program counter by 3.

#### Scenario: Store to $2000
- **GIVEN** X is $42
- **WHEN** the processor executes `$8E $00 $20`
- **THEN** memory $2000 is $42
- **AND** X is $42
- **AND** the program counter is $0003

### Requirement: STY absolute writes Y
`STY` absolute (`$8C`) MUST be three bytes: opcode, address low, address high. It MUST write Y to that address, MUST NOT change Y, N, or Z, and MUST advance the program counter by 3.

#### Scenario: Store to $2000
- **GIVEN** Y is $11
- **WHEN** the processor executes `$8C $00 $20`
- **THEN** memory $2000 is $11
- **AND** Y is $11
- **AND** the program counter is $0003

### Requirement: A missing operand leaves state unchanged
When any of `$A2`, `$A0`, `$A6`, `$A4`, `$86`, `$84`, `$AE`, `$AC`, `$8E`, or `$8C` is given with too few operand bytes, the processor MUST throw and MUST leave registers, flags, memory, and the program counter unchanged.

#### Scenario: LDX immediate with no operand
- **GIVEN** the program counter is $0800
- **WHEN** the processor is given only the byte `$A2`
- **THEN** execution fails
- **AND** the program counter is $0800

#### Scenario: STX absolute with one operand byte
- **GIVEN** X is $11
- **AND** the program counter is $0800
- **WHEN** the processor is given `$8E $00`
- **THEN** execution fails
- **AND** X is $11
- **AND** the program counter is $0800
- **AND** memory $0800 is $00
