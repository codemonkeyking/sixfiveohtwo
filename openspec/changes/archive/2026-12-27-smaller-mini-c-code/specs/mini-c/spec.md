# Spec Delta

## ADDED Requirements

### Requirement: Short code for tests, constants and globals
A test of a comparison MUST branch on the flags that the comparison leaves. A test of a `char` or `int` variable that is global MUST look at the variable without a copy. A constant below 256 MUST take at most 5 bytes to load. An operator that takes a local operand without a push MUST take a global one like that too.

#### Scenario: A test after a compare
- **WHEN** `if (w < 5) { gw = 9; }` is compiled
- **THEN** a branch follows the call of the comparison

#### Scenario: A global on the right side
- **WHEN** `w = w - gw;` is compiled for an `int gw` outside the function
- **THEN** nothing is pushed

### Requirement: A switch on bytes
When all cases of a `switch` are from 0 to 255, each MUST be one compare and one branch, and a value outside of that range MUST go to `default`.

#### Scenario: A value above a byte
- **WHEN** `switch (259)` has `case 3` and `default`
- **THEN** `default` runs
