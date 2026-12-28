# Spec Delta

## ADDED Requirements

### Requirement: Names keep their length as on the host
`asm` MUST write the long form for the same addresses as the host assembler, and MUST refuse a name with two different values with the same message.

#### Scenario: Odd lines with a name below
- **GIVEN** odd lines that use a zero-page constant from the end of the source
- **WHEN** both assemblers get each of them
- **THEN** both refuse it for the same reason, or both write the same bytes
