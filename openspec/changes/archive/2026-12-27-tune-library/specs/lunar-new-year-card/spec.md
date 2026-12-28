# Spec Delta

## ADDED Requirements

### Requirement: The tunes are in abc notation
`examples/lib/lunar/tunes.h` MUST be what `abc` makes of `examples/lib/lunar/tunes.abc`.

#### Scenario: The same file
- **WHEN** `abc lib/lunar/tunes.abc` runs in the shell
- **THEN** it prints `tunes.h`
