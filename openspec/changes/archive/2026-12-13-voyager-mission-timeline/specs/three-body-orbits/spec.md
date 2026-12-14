## ADDED Requirements

### Requirement: Voyager follows the 1977 mission timeline
`examples/orbits.asm` MUST time Voyager 1 by a mission clock in Earth years (one Earth orbit is one year), not by frame count. Voyager MUST start at Earth at launch (1977-09-05), reach Jupiter at 1.495 years (1979-03-05), and reach Saturn at 3.187 years (1980-11-12). Jupiter's and Saturn's periods MUST match 11.86 and 29.46 Earth years to within 0.5%.

#### Scenario: Voyager meets Jupiter
- **WHEN** the mission clock reaches 1.495 years
- **THEN** Voyager's pixel is within Jupiter's disk radius plus 1 px of Jupiter's center

#### Scenario: Voyager meets Saturn
- **WHEN** the mission clock reaches 3.187 years
- **THEN** Voyager's pixel is within Saturn's disk radius plus 1 px of Saturn's center

### Requirement: Voyager leaves Saturn at a steady speed
After Saturn, Voyager MUST move outward along Saturn's encounter direction at about 3.5 AU (56 px) per year, never moving more than 1 px between frames. The trail MUST keep points from launch through at least 4 years.

#### Scenario: Steady outbound speed after Saturn
- **WHEN** the mission clock runs from 3.187 to 3.5 years
- **THEN** Voyager's distance from the Sun grows by 56 px per year to within 10%
- **AND** it never changes by more than 1 px between two frames

#### Scenario: No jump when the frame count passes 255
- **WHEN** the program steps from frame 255 to frame 256
- **THEN** Voyager's distance from the Sun changes by at most 1 px

#### Scenario: Trail covers the cruise to Saturn
- **WHEN** the mission clock reaches 3.187 years
- **THEN** the trail holds points near Earth's launch position, near Jupiter's encounter, and near Saturn's
