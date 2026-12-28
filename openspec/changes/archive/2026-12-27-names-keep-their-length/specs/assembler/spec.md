# Spec Delta

## ADDED Requirements

### Requirement: Both passes agree on the length
An address with a name that is defined below it MUST have the long form, and so MUST every other address with that name, whatever its value. An instruction without a long form MUST be refused there. The assembler MUST refuse a name with two different values.

#### Scenario: A constant below its use
- **GIVEN** `LDA late`, `JMP end`, `late = $10` and `end: RTS` from `$0A00`
- **WHEN** they are assembled
- **THEN** the first bytes are `AD 10 00`, and the `JMP` goes to the `RTS`

#### Scenario: No long form
- **WHEN** `STY late,X` stands above `late = $10`
- **THEN** the error is `must be defined above: late`

#### Scenario: Two values
- **WHEN** `a = 1` and `a = $1000` are in one source
- **THEN** the error is `defined twice: a`
