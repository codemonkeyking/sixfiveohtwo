## ADDED Requirements

### Requirement: go65 -root boots the OS shell
`go65 -root dir` MUST mount `dir` as the OS root and start the shell in the text window when one opens, or else in the terminal, instead of the monitor. A `dir` that does not exist or is not a directory MUST make go65 exit with an error naming it. `-root` with `.asm` files MUST be an error.

#### Scenario: Missing root
- **WHEN** go65 is run with `-root /no/such/dir`
- **THEN** it exits with an error naming `/no/such/dir`

#### Scenario: Shell instead of monitor
- **GIVEN** an existing directory `disk`
- **WHEN** go65 is run with `-root disk`
- **THEN** the first prompt is `/$ ` and not the monitor's `* `
