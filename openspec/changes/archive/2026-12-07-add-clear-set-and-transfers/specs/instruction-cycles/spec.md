# Spec Delta

## ADDED Requirements

### Requirement: Remaining flag and transfer cycle costs
`CLD` `$D8`, `SED` `$F8`, `CLI` `$58`, `SEI` `$78`, `TAX` `$AA`, `TAY` `$A8`, `TXA` `$8A`, `TYA` `$98`, `TSX` `$BA`, and `TXS` `$9A` MUST add 2.

#### Scenario: SED costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$F8`
- **THEN** the cycle total is 2

#### Scenario: TAX costs two cycles
- **GIVEN** a reset processor
- **WHEN** the processor executes `$AA`
- **THEN** the cycle total is 2
