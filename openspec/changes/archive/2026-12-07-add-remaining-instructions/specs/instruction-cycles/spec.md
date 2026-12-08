# Spec Delta

## ADDED Requirements

### Requirement: Jump, stack, and RTI cycle costs
`JMP` abs (`$4C`) MUST add 3. `JMP` ind (`$6C`) MUST add 5. `JSR` (`$20`) MUST add 6. `PHA` (`$48`) and `PHP` (`$08`) MUST add 3. `PLA` (`$68`) and `PLP` (`$28`) MUST add 4. `RTI` (`$40`) MUST add 6.

#### Scenario: JMP absolute costs three cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$4C $00 $20`
- **THEN** the cycle total is 3

#### Scenario: JSR costs six cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$20 $00 $20`
- **THEN** the cycle total is 6

#### Scenario: PLA costs four cycles
- **GIVEN** the stack holds `$42`
- **WHEN** the processor executes `$68`
- **THEN** the cycle total is 4

#### Scenario: Incomplete JMP adds no cycles
- **GIVEN** the cycle total is 2
- **WHEN** the processor is given `$4C $00`
- **THEN** execution fails
- **AND** the cycle total is 2
