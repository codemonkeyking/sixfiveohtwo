# Spec Delta

## ADDED Requirements

### Requirement: Random expressions have their C89 values
Expressions of `char`, `signed char`, `int`, `unsigned`, `long` and `unsigned long` MUST have the value that C89 gives them with a 16-bit `int`, where signed overflow wraps. The tests MUST check this with at least 500 random expressions from a fixed seed, over every operator, casts, assignments, locals and globals.

#### Scenario: A fixed seed
- **WHEN** the tests run
- **THEN** every program prints the values that the test worked out, and a wrong one is reported with its expression

### Requirement: A shift has the type of its left side
The result of `<<` and `>>` MUST have the promoted type of the left side, whatever the type of the count, also when the left side is a constant.

#### Scenario: A constant shifted by a long
- **WHEN** `n` is a `long` of 12
- **THEN** `0L + (13 << n)` is -12288
