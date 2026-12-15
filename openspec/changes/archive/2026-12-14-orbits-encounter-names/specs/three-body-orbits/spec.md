# Spec Delta

## ADDED Requirements

### Requirement: Orbits shows a green title
`examples/orbits.asm` MUST draw "Grand Tour Voyager 2" in green at pixel (8, 4) on every shown frame, using HCHAR and a palette slot other than Voyager's.

#### Scenario: Title is on the page
- **WHEN** the program has drawn its first frame
- **THEN** page 1 has green title pixels in rows 4–11 and none above row 4

### Requirement: Orbits shows the mission date with the full year
`examples/orbits.asm` MUST draw the mission date as `YYYY-MM` in green in the lower right corner, ending 8 px from the right edge and starting 56 px before that. The first frame MUST show `1977-08`. The date MUST follow the mission clock from 1977-08-20 and MUST change when the month changes. The year MUST NOT wrap at 100.

#### Scenario: First frame
- **WHEN** the program has drawn its first frame
- **THEN** the lower right shows `1977-08`

#### Scenario: Later date
- **GIVEN** the mission clock is 2 years and 100/256 of a year
- **WHEN** the next frame is drawn
- **THEN** the lower right shows `1980-01`

#### Scenario: Past the year 2000
- **GIVEN** the mission clock is 23 years
- **WHEN** the next frame is drawn
- **THEN** the lower right shows `2000-08`

### Requirement: Orbits labels the launch and each encounter with its date
The lower left corner MUST show a green label starting at pixel (8, 188), over a black background that erases whatever it replaces. From the first frame it MUST read `Launch 1977-08`. When the flyby turn is applied at Jupiter, Saturn, Uranus or Neptune the label MUST change to `<planet> YYYY-MM`, where the date is the mission date shown at that turn. The label MUST NOT change with the clock between its event and its clearing.

#### Scenario: Launch label
- **WHEN** the program has drawn its first frame
- **THEN** the lower left shows `Launch 1977-08`

#### Scenario: Jupiter label
- **WHEN** the flyby turn is applied at Jupiter
- **THEN** the lower left shows `Jupiter ` followed by the mission date shown at that turn
- **AND** no pixel remains from the `Launch` label

#### Scenario: A longer name replaces a shorter one
- **GIVEN** the label reads `Saturn ` and its date
- **WHEN** the flyby turn is applied at Neptune
- **THEN** the lower left shows `Neptune ` and the new date
- **AND** no pixel remains from the `Saturn` label

#### Scenario: Each planet is labelled once
- **WHEN** the program runs to 12.5 years
- **THEN** the labels `Jupiter`, `Saturn`, `Uranus`, and `Neptune` were each drawn once, in that order

### Requirement: A label is cleared one mission year after its event
A label MUST be cleared one mission year after the event it names, leaving no green pixels in the lower left corner. A new label MUST replace the old one at once, and the clearing time MUST then be one year after the new event.

#### Scenario: Launch label clears after a year
- **GIVEN** the mission clock is 1 year after launch
- **WHEN** the next frame is drawn
- **THEN** the lower left has no green pixels

#### Scenario: An encounter label clears after a year
- **GIVEN** the flyby turn at Uranus drew its label at mission time T
- **WHEN** the mission clock reaches T plus 1 year
- **THEN** the lower left has no green pixels
