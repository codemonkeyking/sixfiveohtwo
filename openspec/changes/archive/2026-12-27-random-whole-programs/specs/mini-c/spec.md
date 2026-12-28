# Spec Delta

## ADDED Requirements

### Requirement: Random programs print what they should
A test MUST compile and run programs from a fixed seed with functions, parameters, loops, `switch`, arrays, structs and pointers, in main memory, in segments and paged, and MUST compare all that they print with values worked out by the host.

#### Scenario: A wrong routine
- **GIVEN** a routine of the library that gives a wrong value
- **WHEN** the test runs
- **THEN** it fails, and shows the seed and the source of the program
