# Spec Delta

## ADDED Requirements

### Requirement: argv keeps quoted words whole
A word that the shell passes with byte 1 for a space MUST be one element of `argv`, with a space in its place, in programs from both compilers.

#### Scenario: One argument with a space
- **GIVEN** a C program that prints each element of `argv` on a line
- **WHEN** the operator runs it with `'a b' c`
- **THEN** `a b` and `c` are printed, each on its own line
