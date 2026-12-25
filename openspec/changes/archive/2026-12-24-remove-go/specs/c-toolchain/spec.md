# Spec Delta

## MODIFIED Requirements

### Requirement: The repo builds a pinned cc65
`make cc65` MUST build the cc65 release named in the repo from source into `tools/cc65/`. When that version is already built, it MUST do nothing. `tools/` MUST be git-ignored. CI MUST build or restore the same version before tests and features run.

#### Scenario: Build once
- **GIVEN** no `tools/cc65/`
- **WHEN** a developer runs `make cc65`
- **THEN** `tools/cc65/bin/cl65 --version` prints the pinned version

#### Scenario: Already built
- **GIVEN** `tools/cc65/` holds the pinned version
- **WHEN** a developer runs `make cc65` again
- **THEN** nothing is rebuilt
