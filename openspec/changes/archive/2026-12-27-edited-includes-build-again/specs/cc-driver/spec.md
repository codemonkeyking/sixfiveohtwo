# Spec Delta

## MODIFIED Requirements

### Requirement: -u skips stages that are up to date
With `-u`, a stage MUST be skipped when its output exists and is not older than its input. Without `-u` every stage MUST run. A stage that reads the source MUST also run when a file that the source includes, at any depth, is newer than its output or missing, or when it did not come to its end the last time.

#### Scenario: Nothing changed
- **GIVEN** `hi.img` is newer than `hi.c`, `hi.i` and `hi.asm`
- **WHEN** the operator enters `cc -u -o hi.img hi.c`
- **THEN** no stage runs

#### Scenario: An edited header
- **GIVEN** a program that is built, whose `one.h` includes `two.h`
- **WHEN** `two.h` changes and the operator enters `cc -u -o hi.img hi.c`
- **THEN** all stages run

#### Scenario: A header with a mistake
- **GIVEN** a header with `#error no`
- **WHEN** the operator builds the program twice
- **THEN** both builds show the error
