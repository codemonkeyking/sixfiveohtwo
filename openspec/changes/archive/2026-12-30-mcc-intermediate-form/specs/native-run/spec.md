# Spec Delta

## MODIFIED Requirements

### Requirement: Native mode needs the tools
While `/bin/run`, `/bin/cc` and `/bin/asm` (and for C `/bin/cpp`, `/bin/mcc` and `/bin/mcg65`) are not images that fit in memory, plain or with segments, native mode MUST build as `-build host` does.

#### Scenario: Only an assembler
- **GIVEN** native mode and a root without `/bin/run`
- **WHEN** the operator enters `hello` for `bin/hello.asm`
- **THEN** the host assembles it and it runs
