# Spec Delta

## ADDED Requirements

### Requirement: A fresh image runs directly
In native build mode a command that resolves to `name.asm` or `name.c` MUST run `name.img` beside it, as any image and without `run`, when that is an image that loads and is not older than the source.

#### Scenario: A redirect after the first run
- **GIVEN** native mode, all the tools in `/bin`, and a program that was built by an earlier run
- **WHEN** the operator enters it with `> out.txt`
- **THEN** the host file `out.txt` holds its output, and no `run` line is shown

### Requirement: Native mode needs the tools
While `/bin/run`, `/bin/cc` and `/bin/asm` (and for C `/bin/cpp` and `/bin/mcc`) are not images that fit in memory, plain or with segments, native mode MUST build as `-build host` does.

#### Scenario: Only an assembler
- **GIVEN** native mode and a root without `/bin/run`
- **WHEN** the operator enters `hello` for `bin/hello.asm`
- **THEN** the host assembles it and it runs

## REMOVED Requirements

### Requirement: Native mode falls back until the tools exist
**Reason**: The host has no C compiler of its own to bootstrap with; a new requirement says what is left.
**Migration**: None.
