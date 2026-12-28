# Spec Delta

## ADDED Requirements

### Requirement: Branches grow as on the host
`asm` MUST make the same branches long as the host assembler. It MAY refuse a source with over 4,096 of them, or with over 128 labels between branches that wait for theirs.

#### Scenario: Random lines
- **GIVEN** random lines with branches of up to 88 lines in both directions
- **WHEN** both assemblers get them
- **THEN** the images are equal
