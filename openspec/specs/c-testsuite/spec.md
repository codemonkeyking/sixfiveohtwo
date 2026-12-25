# c-testsuite Specification

## Purpose

TBD - created by archiving change add-c-testsuite. Update Purpose after archive.

## Requirements

### Requirement: Fetching the suite
`make c-testsuite-fetch` MUST download c-testsuite at one pinned commit into a directory that git ignores, and the repository MUST NOT contain any of its test files.

#### Scenario: The suite is fetched at the pinned commit
- **GIVEN** no fetched suite
- **WHEN** `make c-testsuite-fetch` runs
- **THEN** the `c89` tests and their `.expected` files are in the ignored directory
- **AND** `git status` shows no new tracked file

### Requirement: Running the C89 tests
The test MUST compile every test tagged `c89` with `mcc`, run the result in the OS shell, and compare its output with the test's `.expected` file; a test passes only when both steps succeed and the output matches.

#### Scenario: A passing test
- **GIVEN** the fetched suite and a `c89` test that `mcc` supports
- **WHEN** the test runs
- **THEN** `mcc` writes the `.asm` file without an error
- **AND** the program's output equals the `.expected` file

#### Scenario: The suite is not fetched
- **GIVEN** no fetched suite
- **WHEN** `go test` runs without `C_TESTSUITE_REQUIRED`
- **THEN** the test is skipped with a message that names `make c-testsuite-fetch`

#### Scenario: The suite is required
- **GIVEN** no fetched suite
- **WHEN** `make c-testsuite` runs
- **THEN** it fetches the suite first, and the test fails rather than skips if the files are still missing

### Requirement: The skip list matches the results
A committed skip list MUST name each `c89` test that does not pass, with a short reason. The run MUST fail when a test outside the list does not pass, and when a test on the list passes.

#### Scenario: A new failure
- **GIVEN** a test that passes and is not on the skip list
- **WHEN** a change makes `mcc` fail it
- **THEN** the run fails and names the test

#### Scenario: A test starts to pass
- **GIVEN** a test on the skip list
- **WHEN** `mcc` begins to pass it
- **THEN** the run fails and says to remove it from the list

### Requirement: The run reports a summary
The run MUST print the number of tests that passed, were skipped and failed, so a change can be judged by how many more tests pass.

#### Scenario: The summary
- **WHEN** the run finishes
- **THEN** it prints one line with the three counts

### Requirement: Both hosts run the suite
The Go host and the Rust host MUST both run the C89 tests against the one skip list. `make rust-c-testsuite` MUST fetch the suite and fail if its files are missing.

#### Scenario: Same counts
- **WHEN** `make c-testsuite` and `make rust-c-testsuite` run
- **THEN** both report the same numbers of passed, skipped and failed tests
