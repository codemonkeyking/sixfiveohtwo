# Spec Delta

## ADDED Requirements

### Requirement: An assembly include can start at the root
When the shell assembles an `.asm` file, an `.include` path that starts with `/` MUST resolve from the mounted root, not from the host's file system. Any other `.include` path MUST still resolve from the including file's directory.

#### Scenario: An include from the root
- **GIVEN** a root holding `lib/hi.asm`, which prints `HI`, and `a/b/run.asm`, which includes `"/lib/hi.asm"`
- **WHEN** the operator enters `./a/b/run.asm`
- **THEN** the screen shows `HI`

#### Scenario: A root include cannot leave the root
- **GIVEN** `run.asm` includes `"/../outside.asm"`
- **WHEN** the operator enters `./run.asm`
- **THEN** it fails to assemble and nothing outside the root is read
