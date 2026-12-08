# Spec Delta

## ADDED Requirements

### Requirement: Index register load and store cycle costs
`LDX` immediate (`$A2`) and `LDY` immediate (`$A0`) MUST add 2. `LDX` zero page (`$A6`), `LDY` zero page (`$A4`), `STX` zero page (`$86`), and `STY` zero page (`$84`) MUST add 3. `LDX` absolute (`$AE`), `LDY` absolute (`$AC`), `STX` absolute (`$8E`), and `STY` absolute (`$8C`) MUST add 4.

#### Scenario: Immediate LDX costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A2 $00`
- **THEN** the cycle total is 2

#### Scenario: Zero-page STY costs three cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$84 $10`
- **THEN** the cycle total is 3

#### Scenario: Absolute LDY costs four cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$AC $00 $20`
- **THEN** the cycle total is 4

#### Scenario: Incomplete LDX adds no cycles
- **GIVEN** the cycle total is 2
- **WHEN** the processor is given only the byte `$A2`
- **THEN** execution fails
- **AND** the cycle total is 2
