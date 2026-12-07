# Spec Delta

## MODIFIED Requirements

### Requirement: Each completed instruction adds its cycle cost
The processor MUST add cycles only for an instruction it completes. `LDA` immediate (`$A9`) MUST add 2. `LDA` zero page (`$A5`) MUST add 3. `STA` zero page (`$85`) MUST add 3. `RTS` (`$60`) MUST add 6. `BRK` (`$00`) MUST add 7. The total MUST persist across later executions on the same processor.

#### Scenario: Immediate load costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A9 $42`
- **THEN** the cycle total is 2

#### Scenario: Zero-page load costs three cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A5 $10`
- **THEN** the cycle total is 3

#### Scenario: Zero-page store costs three cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$85 $10`
- **THEN** the cycle total is 3

#### Scenario: RTS costs six cycles
- **GIVEN** a reset processor
- **AND** the stack holds a return address
- **WHEN** the processor executes `$60`
- **THEN** the cycle total is 6

#### Scenario: BRK costs seven cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$00`
- **THEN** the cycle total is 7

#### Scenario: Costs accumulate across instructions and executions
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A9 $42 $85 $10` and then executes `$A5 $10`
- **THEN** the cycle total is 8
