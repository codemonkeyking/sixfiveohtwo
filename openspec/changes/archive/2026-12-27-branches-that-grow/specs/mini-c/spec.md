# Spec Delta

## ADDED Requirements

### Requirement: Tests branch directly where they reach
The code that `mcc` writes for a test MUST branch to its label without a `JMP` when the label is in reach of a branch.

#### Scenario: A short if
- **WHEN** `if (n) { n = 1; }` is compiled
- **THEN** the program has no `JMP` for the test
