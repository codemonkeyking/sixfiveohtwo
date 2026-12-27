# Spec Delta

## MODIFIED Requirements

### Requirement: Program limits
mcc MUST accept at least 254 functions and 254 file-scope variables, each counted with those of the library headers, 64 enum constants, 32 typedef names and 128 types in one program. Going past a limit MUST be an error that names it.

#### Scenario: Many functions
- **GIVEN** a source with 150 small functions that `main` calls
- **WHEN** it is compiled and run
- **THEN** the program prints the sum of their results

#### Scenario: The last function and the last global
- **GIVEN** a source without headers that has 254 functions, `main` among them, and 254 globals
- **WHEN** it is compiled and run
- **THEN** the last function gives the value of the last global

#### Scenario: One too many
- **GIVEN** the same source with one more function, or one more global
- **WHEN** it is compiled
- **THEN** mcc reports `too many functions`, or `too many globals`
