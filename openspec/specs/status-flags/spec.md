# status-flags Specification

## Purpose

Owns overflow and the one-byte instructions that set or clear carry and overflow without touching the accumulator.

## Requirements

### Requirement: A reset processor has overflow clear
A newly created processor MUST report overflow as clear.

#### Scenario: Reset overflow
- **WHEN** a processor is created
- **THEN** overflow is clear

### Requirement: CLC clears carry
`CLC` (`$18`) MUST be one byte. It MUST clear carry and MUST NOT change the accumulator, N, Z, or overflow. It MUST advance the program counter by 1.

#### Scenario: CLC after carry was set
- **GIVEN** carry is set
- **AND** the accumulator is $42
- **WHEN** the processor executes `$18`
- **THEN** carry is clear
- **AND** the accumulator is $42
- **AND** the program counter is $0001

### Requirement: SEC sets carry
`SEC` (`$38`) MUST be one byte. It MUST set carry and MUST NOT change the accumulator, N, Z, or overflow. It MUST advance the program counter by 1.

#### Scenario: SEC after reset
- **GIVEN** a reset processor
- **WHEN** the processor executes `$38`
- **THEN** carry is set
- **AND** the program counter is $0001

### Requirement: CLV clears overflow
`CLV` (`$B8`) MUST be one byte. It MUST clear overflow and MUST NOT change the accumulator, N, Z, or carry. It MUST advance the program counter by 1.

#### Scenario: CLV after overflow was set
- **GIVEN** overflow is set
- **AND** carry is set
- **WHEN** the processor executes `$B8`
- **THEN** overflow is clear
- **AND** carry is set
- **AND** the program counter is $0001
