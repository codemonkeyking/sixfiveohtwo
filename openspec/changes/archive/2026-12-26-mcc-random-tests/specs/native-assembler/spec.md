# Spec Delta

## ADDED Requirements

### Requirement: Random lines match the host assembler
The tests MUST give `asm` and the host assembler the same random source from a fixed seed, with every legal opcode, and the images MUST be equal.

#### Scenario: A fixed seed
- **WHEN** the tests run
- **THEN** both images have the same origin and bytes
