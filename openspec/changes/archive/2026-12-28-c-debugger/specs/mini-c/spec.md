# Spec Delta

## ADDED Requirements

### Requirement: The assembly can name the variables of the source
With `-g`, `mcc` MUST write comments that give the name, type and place of each parameter, local, `static` and global, where a local's scope begins and ends, and the members of each struct and union. The assembled bytes MUST be the same as without `-g`, and `mcc` MUST still compile itself.

#### Scenario: A local in a block
- **WHEN** a block declares `int n`
- **THEN** the comment stands before the code that can use `n`, and another marks the end of the block

#### Scenario: The same program
- **WHEN** a program with structs, blocks and statics is compiled with and without `-g`
- **THEN** both assemble to the same image
