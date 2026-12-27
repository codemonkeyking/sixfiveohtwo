# Spec Delta

## ADDED Requirements

### Requirement: -d lists what cpp reads
`cpp -d dir/name.c` MUST also write `dir/.name.d`: the files that the source includes, at any depth, and for `<x.h>` those of the library with that name, a name on each line and before the file is opened, and a line with a dot at the end. A name MUST start at `dir`, or with a slash. A run that fails MUST leave the list without the dot. Without `-d` it MUST NOT write a list.

#### Scenario: An include and what it includes
- **GIVEN** `src/p.c`, which includes `../lib/one.h`, which includes `two.h`
- **WHEN** the operator enters `cpp -d src/p.c`
- **THEN** `src/.p.d` has `../lib/one.h`, `../lib/two.h` and a dot
