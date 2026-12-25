# Spec Delta

## ADDED Requirements

### Requirement: The timer keeps the pace
Each frame of `examples/orbits.asm` MUST take 107,000 cycles, give or take 1 percent, by the interval timer and not by the time its drawing takes, so that 575 frames, one Earth year, last a minute.

#### Scenario: Frames with and without a label
- **WHEN** a frame draws the label of a flyby, and another only the planets
- **THEN** both take the same time
