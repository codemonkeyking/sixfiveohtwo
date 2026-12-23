# Spec Delta

## ADDED Requirements

### Requirement: Macros of a system header
At `#include <name.h>`, `cpp` MUST define the macros in `/lib/mcc/name.def` when that file exists, and MUST pass the `#include` line through either way. Including the header twice MUST NOT be an error. Later lines MUST keep their line numbers in errors.

#### Scenario: A register name
- **GIVEN** a source that includes `<go65.h>` and stores to `SNDVOL`
- **WHEN** it is preprocessed
- **THEN** the output holds `#include <go65.h>` and the register's address `0x0930` in place of the name

#### Scenario: A header without macros
- **WHEN** a source that includes `<stdio.h>` is preprocessed
- **THEN** the line passes through and no error is shown

#### Scenario: The same header from two files
- **GIVEN** `main.c` and the `defs.h` it includes, which both include `<go65.h>`
- **WHEN** `main.c` is preprocessed
- **THEN** no error is shown
