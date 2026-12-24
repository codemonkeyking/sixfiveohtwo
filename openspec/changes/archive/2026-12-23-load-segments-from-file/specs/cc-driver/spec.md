# Spec Delta

## ADDED Requirements

### Requirement: -paged keeps the segments in the file
`cc -paged file.c` MUST compile with `mcc -paged`, and the image MUST hold the segments and run. `-paged` together with `-overlay` MUST print the usage line and build nothing.

#### Scenario: Build and run
- **GIVEN** a root with `many.c`
- **WHEN** the operator enters `cc -paged -o /bin/many many.c` and then `many`
- **THEN** the shell shows `sum 11175`

#### Scenario: Both options
- **WHEN** the operator enters `cc -paged -overlay many.c`
- **THEN** the usage line is shown and there is no `a.out`
