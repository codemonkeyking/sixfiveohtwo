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

### Requirement: A reset processor has D and I clear
A newly created processor MUST report decimal and interrupt-disable as clear.

#### Scenario: Reset D and I
- **WHEN** a processor is created
- **THEN** decimal is clear
- **AND** interrupt-disable is clear

### Requirement: CLD and SED toggle decimal
`CLD` `$D8` MUST clear D. `SED` `$F8` MUST set D. Each MUST be one byte and MUST NOT change A, N, Z, C, V, or I. While D is set, ADC and SBC MUST use decimal arithmetic (see `add-subtract`).

#### Scenario: SED then CLD
- **GIVEN** a reset processor
- **WHEN** the processor executes `$F8`
- **THEN** decimal is set
- **AND** the program counter is $0001

#### Scenario: ADC is decimal after SED
- **GIVEN** the accumulator is $09
- **AND** carry is clear
- **WHEN** the processor executes `$F8 $69 $01`
- **THEN** the accumulator is $10
- **AND** decimal is set

### Requirement: CLI and SEI toggle interrupt-disable
`CLI` `$58` MUST clear I. `SEI` `$78` MUST set I. Each MUST be one byte and MUST NOT change A, N, Z, C, V, or D.

#### Scenario: SEI then CLI
- **GIVEN** a reset processor
- **WHEN** the processor executes `$78`
- **THEN** interrupt-disable is set
- **AND** the program counter is $0001
