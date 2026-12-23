# Spec Delta

## ADDED Requirements

### Requirement: argv holds every word
`argv` MUST hold every word of the command line, up to 126 after the command word, followed by a null pointer.

#### Scenario: More than eight arguments
- **GIVEN** `bin/cecho.c` built with cc65
- **WHEN** the operator enters `cecho 1 2 3 4 5 6 7 8 9 10`
- **THEN** the screen shows `11 1 2 3 4 5 6 7 8 9 10`
