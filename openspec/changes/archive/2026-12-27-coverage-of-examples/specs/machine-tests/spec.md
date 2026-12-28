# Spec Delta

## ADDED Requirements

### Requirement: The lines that the suites run can be seen
`make coverage` MUST run the suites of `examples/test/`, or the one with `T=`, and print which lines of `examples/` they ran.

#### Scenario: One suite
- **WHEN** `make coverage T=test/num8_test.asm` runs
- **THEN** it prints a row for `lib/bin/num8.asm`
