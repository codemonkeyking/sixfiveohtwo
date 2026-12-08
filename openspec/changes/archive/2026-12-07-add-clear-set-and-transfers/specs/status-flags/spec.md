# Spec Delta

## ADDED Requirements

### Requirement: A reset processor has D and I clear
A newly created processor MUST report decimal and interrupt-disable as clear.

#### Scenario: Reset D and I
- **WHEN** a processor is created
- **THEN** decimal is clear
- **AND** interrupt-disable is clear

### Requirement: CLD and SED toggle decimal
`CLD` `$D8` MUST clear D. `SED` `$F8` MUST set D. Each MUST be one byte and MUST NOT change A, N, Z, C, V, or I. ADC and SBC MUST keep binary arithmetic while D is set.

#### Scenario: SED then CLD
- **GIVEN** a reset processor
- **WHEN** the processor executes `$F8`
- **THEN** decimal is set
- **AND** the program counter is $0001

#### Scenario: ADC stays binary after SED
- **GIVEN** the accumulator is $09
- **AND** carry is clear
- **WHEN** the processor executes `$F8 $69 $01`
- **THEN** the accumulator is $0A
- **AND** decimal is set

### Requirement: CLI and SEI toggle interrupt-disable
`CLI` `$58` MUST clear I. `SEI` `$78` MUST set I. Each MUST be one byte and MUST NOT change A, N, Z, C, V, or D.

#### Scenario: SEI then CLI
- **GIVEN** a reset processor
- **WHEN** the processor executes `$78`
- **THEN** interrupt-disable is set
- **AND** the program counter is $0001
