# Spec Delta

## MODIFIED Requirements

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
