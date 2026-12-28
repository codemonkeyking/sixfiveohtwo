# Spec Delta

## ADDED Requirements

### Requirement: Many values on a line
The compiler MUST write the bytes of initialized data and strings with up to 32 on each `.byte` line, and MUST start a new line for each object, string and address.

#### Scenario: A table
- **WHEN** `char t[40] = {1, 2, 255};` is compiled
- **THEN** there is a line with 32 values and one with 8
