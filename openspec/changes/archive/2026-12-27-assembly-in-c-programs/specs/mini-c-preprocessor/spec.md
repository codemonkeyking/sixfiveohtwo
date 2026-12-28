# Spec Delta

## ADDED Requirements

### Requirement: Assembly passes through
`cpp` MUST write `#include "name.asm"` to its output with the path as it is from the directory of the source, and MUST put the file on the list of `-d`. A file that is missing MUST be an error with the file and line of the `#include`.

#### Scenario: In a header
- **GIVEN** `bin/p.c` includes `../kit/mix.h`, which includes `fast/mix.asm`
- **THEN** the output has `#include "../kit/fast/mix.asm"`

#### Scenario: Missing
- **WHEN** the file is not there
- **THEN** `cpp` prints `p.c:2: cannot open mix.asm`
