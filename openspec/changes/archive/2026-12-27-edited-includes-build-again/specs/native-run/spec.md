# Spec Delta

## MODIFIED Requirements

### Requirement: A fresh image runs directly
In native build mode a command that resolves to `name.asm` or `name.c` MUST run `name.img` beside it, as any image and without `run`, when that is an image that loads and is not older than the source and the files that it includes.

#### Scenario: A redirect after the first run
- **GIVEN** native mode, all the tools in `/bin`, and a program that was built by an earlier run
- **WHEN** the operator enters it with `> out.txt`
- **THEN** the host file `out.txt` holds its output, and no `run` line is shown

#### Scenario: An edited include
- **GIVEN** native mode and `bin/p.asm`, which is built and includes `letter.asm`
- **WHEN** `letter.asm` changes and the operator enters `p`
- **THEN** the program is built again and then runs
