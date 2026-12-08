# register-transfers Specification

## Purpose

Lets programs copy A, X, Y, and S so index and stack-pointer values can move between registers.

## Requirements

### Requirement: TAX TAY TXA and TYA copy with N and Z
`TAX` `$AA`, `TAY` `$A8`, `TXA` `$8A`, and `TYA` `$98` MUST be one byte. Each MUST copy A to X, A to Y, X to A, or Y to A, set N from bit 7 of the destination, set Z when the destination is zero, and MUST NOT change the source or C.

#### Scenario: TAX copies A to X
- **GIVEN** the accumulator is $80
- **WHEN** the processor executes `$AA`
- **THEN** X is $80
- **AND** the accumulator is $80
- **AND** the negative flag is set
- **AND** the program counter is $0001

#### Scenario: TXA of zero sets Z
- **GIVEN** X is $00
- **AND** the accumulator is $01
- **WHEN** the processor executes `$8A`
- **THEN** the accumulator is $00
- **AND** the zero flag is set
- **AND** X is $00

### Requirement: TSX copies S to X with N and Z
`TSX` `$BA` MUST be one byte. It MUST copy S to X, set N from bit 7 of X, set Z when X is zero, and MUST NOT change S.

#### Scenario: TSX from a full stack
- **GIVEN** a reset processor
- **WHEN** the processor executes `$BA`
- **THEN** X is $FF
- **AND** the negative flag is set
- **AND** the program counter is $0001

### Requirement: TXS copies X to S without flags
`TXS` `$9A` MUST be one byte. It MUST copy X to S and MUST NOT change X, A, N, Z, or C.

#### Scenario: TXS leaves flags
- **GIVEN** X is $10
- **AND** the accumulator is $80
- **AND** the negative flag is set
- **WHEN** the processor executes `$9A`
- **THEN** S is $10
- **AND** X is $10
- **AND** the accumulator is $80
- **AND** the negative flag is set
