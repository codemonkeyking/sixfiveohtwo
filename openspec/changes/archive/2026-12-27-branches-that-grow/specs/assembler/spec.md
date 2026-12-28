# Spec Delta

## ADDED Requirements

### Requirement: Branches that grow
The assembler MUST accept `JEQ`, `JNE`, `JCC`, `JCS`, `JMI`, `JPL`, `JVC` and `JVS` with an address. It MUST write the branch of two bytes when that reaches the target, and else the opposite branch over a `JMP`. It MUST be long as well when an origin, an `.overlay` line or a constant with a name in its value stands between it and a target below, and when it is below `$0200`. These names MUST be refused as names of constants.

#### Scenario: Near and far
- **WHEN** `JCS end` stands 127 bytes before `end`, and then 128
- **THEN** it is `B0 7F`, and then `90 03 4C` with the address

#### Scenario: One makes another grow
- **GIVEN** a branch that just reaches its label, and between them another that does not reach its own
- **WHEN** they are assembled
- **THEN** both are long, and every label has its right address
