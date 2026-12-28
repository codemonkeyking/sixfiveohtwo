# machine-tests Specification

## Purpose

Tests of the programs in `examples/` that are written in C and assembly themselves and run in the machine, with their frameworks and their runner.

## Requirements

### Requirement: Tests in C
`/lib/test/test.h` MUST give checks of numbers, strings and conditions. A test program MUST print a line of TAP for each test and the plan at its end, and MUST exit with 1 when a test failed. A wrong check MUST be told with its file, line, text and both values, and MUST NOT end its test.

#### Scenario: A wrong number
- **WHEN** line 4 of `a_test.c` has `EQ(1 + 1, 3)`
- **THEN** `# a_test.c:4: 1 + 1: 2, not 3` is printed before the line `not ok` of its test

### Requirement: Tests in assembly
`/lib/test/test.asm` MUST give checks of A, X, Y, the carry, zero and negative flags, bytes, words and strings, with the same output as in C, but with the number of the check in its test for the place. A check MUST leave the registers and the flags as they were.

#### Scenario: Several checks of one call
- **WHEN** `want_a`, `want_x` and `want_c` follow a call
- **THEN** each sees what the call left

### Requirement: Running tests
`tdd` MUST run each file that it is given, or `*_test.c` and `*_test.asm` of the directory and of `test/` in it. It MUST print a line for each file, what was wrong in those that fail, and the sums, and exit with 1 when something failed. A file that fails, does not build or stops before its plan MUST count as failed and MUST NOT keep the others from running.

#### Scenario: One does not build
- **GIVEN** three files of tests, and the second does not compile
- **WHEN** the operator enters `tdd`
- **THEN** the second is shown as one that does not build, and the third runs

### Requirement: The suites are a gate
`make test` MUST fail when a file of `examples/test/` does. `make tdd` MUST run them alone, or one with `T=`.

#### Scenario: A rule of a game breaks
- **WHEN** a change makes a check of `rails_test.c` wrong
- **THEN** `make test` fails and shows the check

### Requirement: The lines that the suites run can be seen
`make coverage` MUST run the suites of `examples/test/`, or the one with `T=`, and print which lines of `examples/` they ran.

#### Scenario: One suite
- **WHEN** `make coverage T=test/num8_test.asm` runs
- **THEN** it prints a row for `lib/bin/num8.asm`
