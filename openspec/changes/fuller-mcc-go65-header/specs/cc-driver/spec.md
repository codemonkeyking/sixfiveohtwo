# Spec Delta

## ADDED Requirements

### Requirement: cc builds the carols player
`cc -o carols.img carols.c` MUST build `examples/bin/carols.c` inside the machine, unchanged. The program MUST play the same notes, on the same timer ticks, as the cc65 build, and MUST quit on a key.

#### Scenario: Same notes as the cc65 build
- **GIVEN** both builds of `carols.c` and the same random seed
- **WHEN** each plays its first song
- **THEN** the periods and gates stored for each voice are the same on every tick
