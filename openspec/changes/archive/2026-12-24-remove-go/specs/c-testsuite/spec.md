# Spec Delta

## MODIFIED Requirements

### Requirement: Running the C89 tests
The test MUST compile every test tagged `c89` with `mcc`, run the result in the OS shell, and compare its output with the test's `.expected` file; a test passes only when both steps succeed and the output matches.

#### Scenario: A passing test
- **GIVEN** the fetched suite and a `c89` test that `mcc` supports
- **WHEN** the test runs
- **THEN** `mcc` writes the `.asm` file without an error
- **AND** the program's output equals the `.expected` file

#### Scenario: The suite is not fetched
- **GIVEN** no fetched suite
- **WHEN** `make bdd` runs without `C_TESTSUITE_REQUIRED`
- **THEN** the test is skipped with a message that names `make c-testsuite-fetch`

#### Scenario: The suite is required
- **GIVEN** no fetched suite
- **WHEN** `make c-testsuite` runs
- **THEN** it fetches the suite first, and the test fails rather than skips if the files are still missing

## REMOVED Requirements

### Requirement: Both hosts run the suite
**Reason**: There is one host.
**Migration**: `make c-testsuite` runs the suite.
