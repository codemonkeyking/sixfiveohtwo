# Spec Delta

## MODIFIED Requirements

### Requirement: A line that is too long after expansion runs nothing
When the expanded line has more than 254 characters or more than 127 words, the shell MUST print `too many arguments` and run no part of it.

#### Scenario: Too many files
- **GIVEN** a directory `d` holding 60 files with names of 8 characters
- **WHEN** the operator enters `rm d/*`
- **THEN** the shell prints `too many arguments`
- **AND** all 60 files are still there
