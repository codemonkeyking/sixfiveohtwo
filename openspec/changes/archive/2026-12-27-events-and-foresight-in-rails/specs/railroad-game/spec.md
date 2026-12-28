# Spec Delta

## ADDED Requirements

### Requirement: Events
From the third turn on, about one round in eight MUST have an event, which all see marked or told, and which ends with the round. In a strike no engine is loaded or unloaded in one city. In a flood no engine runs to one city or to the mileposts around it. In snow each milepost in the mountains counts as two.

#### Scenario: A flood
- **GIVEN** a flood at Pittsburgh
- **WHEN** an engine runs there
- **THEN** it stops two mileposts before, and goes on in the next round

### Requirement: Computers look ahead
A computer MUST choose its contract by what it pays, the track and the time it takes, and also by what the best contract after it would be worth from where it ends.

#### Scenario: One on the way of the other
- **GIVEN** two contracts that are worth the same, and a third for goods of the city where the first one ends
- **WHEN** a computer chooses
- **THEN** it takes the first one
