# Spec Delta

## ADDED Requirements

### Requirement: cc builds carols
`cc -o carols.img carols.c` MUST build `examples/bin/carols.c` inside the machine. The program MUST play the notes of its songs, each on its timer tick, and MUST quit on a key.

#### Scenario: The notes are known
- **GIVEN** the time of day that a test sets
- **WHEN** the first song plays
- **THEN** the periods and gates stored for each voice are the recorded ones on every tick

## REMOVED Requirements

### Requirement: cc builds the carols player
**Reason**: It compared with the build from cc65; see `cc builds carols`.
**Migration**: None.
