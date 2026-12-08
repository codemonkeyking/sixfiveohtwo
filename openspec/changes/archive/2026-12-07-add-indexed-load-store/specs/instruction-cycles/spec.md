# Spec Delta

## ADDED Requirements

### Requirement: Indexed load and store cycle costs
Zero-page indexed load/store (`$B5`, `$95`, `$B4`, `$94`, `$B6`, `$96`) MUST add 4. Indexed indirect (`$A1`, `$81`) MUST add 6. `STA (ind),Y` (`$91`) MUST add 6. `STA` abs,X (`$9D`) and abs,Y (`$99`) MUST add 5. Absolute indexed loads (`$BD`, `$B9`, `$BE`, `$BC`) MUST add 4, plus 1 on a page cross. `LDA (ind),Y` (`$B1`) MUST add 5, plus 1 on a page cross.

#### Scenario: LDA zp,X costs four cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$B5 $00`
- **THEN** the cycle total is 4

#### Scenario: LDA abs,X page cross costs five cycles
- **GIVEN** X is $01
- **WHEN** the processor executes `$BD $FF $20`
- **THEN** the cycle total is 5

#### Scenario: STA abs,X costs five cycles with a page cross
- **GIVEN** X is $01
- **WHEN** the processor executes `$9D $FF $20`
- **THEN** the cycle total is 5

#### Scenario: LDA (ind,X) costs six cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$A1 $00`
- **THEN** the cycle total is 6

#### Scenario: Incomplete STA abs,X adds no cycles
- **GIVEN** the cycle total is 2
- **WHEN** the processor is given `$9D $00`
- **THEN** execution fails
- **AND** the cycle total is 2
