# Spec Delta

## ADDED Requirements

### Requirement: The arms of a conditional have one type
The value of `a ? b : c` MUST have the common type of `b` and `c`, whichever arm is taken: integers convert as for the arithmetic operators, and a pointer beside an integer 0 or a `void *` gives a pointer.

#### Scenario: A long beside a char
- **WHEN** `v` is a `char` of 1
- **THEN** `v ? 65536L : v` is 65536 and `v ? v : 65536L` is 1

#### Scenario: A negative int beside a long
- **WHEN** `n` is an `int` of -2
- **THEN** `n ? n : 5L` is -2 as a `long`

#### Scenario: A pointer beside 0
- **WHEN** `p` points to an `int` of 7
- **THEN** `*(1 ? p : 0)` is 7
