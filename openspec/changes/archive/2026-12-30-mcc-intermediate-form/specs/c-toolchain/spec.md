# Spec Delta

## MODIFIED Requirements

### Requirement: The tools build themselves
`examples/bin` MUST hold the images of `mcc`, `mcg65`, `cpp`, `asm`, `cc`, `run` and `make`. Built from their sources in the repository with these images, each MUST come out the same, byte for byte. `make tools` MUST bring the images up to date after a change.

#### Scenario: A change to the compiler
- **GIVEN** an edit to `examples/src/mcc/gen.c` that changes the code it writes
- **WHEN** the tests run
- **THEN** they fail and name `make tools`
- **AND** they pass after `make tools`

## ADDED Requirements

### Requirement: The host names a missing second half
With `-build host`, a root that has `/bin/mcc` but not `/bin/mcg65` MUST be refused with a message that names the missing file.

#### Scenario: No mcg65 in the root
- **GIVEN** a root without `/bin/mcg65`
- **WHEN** the operator runs `./hello.c` with `-build host`
- **THEN** the shell prints `./hello.c: no C compiler: /bin/mcg65 is missing`
