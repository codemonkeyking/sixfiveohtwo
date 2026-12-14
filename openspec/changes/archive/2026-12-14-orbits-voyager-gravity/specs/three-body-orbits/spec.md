## MODIFIED Requirements

### Requirement: Orbits example maps three bodies onto the bitmap
`examples/orbits.asm` MUST `.include` `include/kernal.asm`, JSR GRAPH, SETPAL distinct colors, and each frame BCLS then FOVAL the Sun and Mercury through Saturn, and plot Voyager 1, on hires page 1 (bank 2). Planets MUST move on circles at their real periods from their 1977-09-05 longitudes. The Sun MUST use a larger FOVAL radius than Jupiter, and Jupiter larger than Earth. The file MUST comment what it draws.

#### Scenario: First frame paints the Sun on aux
- **GIVEN** a computer with kernal loaded
- **WHEN** `examples/orbits.asm` has run through the first BCLS and Sun FOVAL
- **THEN** bank 2 pixel (200, 100) is the Sun palette index

#### Scenario: Bodies differ in size
- **GIVEN** a computer with kernal loaded
- **WHEN** `examples/orbits.asm` has drawn one frame
- **THEN** the Sun disk covers more bank 2 pixels than Jupiter
- **AND** Jupiter covers more than Earth

### Requirement: Voyager follows the 1977 mission timeline
`examples/orbits.asm` MUST move Voyager 1 by fixed-point integration of the Sun's gravity on a heliocentric position and velocity, starting at Earth on 1977-09-05 with a fixed launch velocity, timed by the mission clock in Earth years. Voyager MUST pass within 0.05 AU of Jupiter between 1.45 and 1.55 years (real: 1.495) and of Saturn between 3.10 and 3.30 years (real: 3.187). Jupiter's and Saturn's periods MUST match 11.86 and 29.46 Earth years to within 0.5%.

#### Scenario: Voyager meets Jupiter
- **WHEN** the mission clock runs from 1.45 to 1.55 years
- **THEN** Voyager comes within 0.05 AU of Jupiter
- **AND** its pixel comes within Jupiter's disk radius plus 1 px of Jupiter's center

#### Scenario: Voyager meets Saturn
- **WHEN** the mission clock runs from 3.10 to 3.30 years
- **THEN** Voyager comes within 0.05 AU of Saturn
- **AND** its pixel comes within Saturn's disk radius plus 1 px of Saturn's center

### Requirement: Voyager leaves Saturn at a steady speed
After Saturn, Voyager MUST coast outward under the Sun's gravity at a heliocentric speed of 3.6 AU per year (about 17 km/s) within 15%, never moving more than 1 px between frames while it is on screen. The trail MUST keep points from launch through at least 4 years.

#### Scenario: Steady outbound speed after Saturn
- **WHEN** the mission clock reaches 3.5 years
- **THEN** Voyager's heliocentric speed is 3.6 AU per year within 15%
- **AND** its distance from the Sun is growing

#### Scenario: No jump when the frame count passes 255
- **WHEN** the program steps through every frame up to 3.5 years, including frame 255 to 256
- **THEN** Voyager's pixel never moves more than 1 px between two frames while it is on screen

#### Scenario: Trail covers the cruise to Saturn
- **WHEN** the mission clock reaches 3.5 years
- **THEN** the trail holds points near Earth's launch position, near Jupiter's encounter, and near Saturn's

## ADDED Requirements

### Requirement: Orbits draws distances on a square-root scale
The Sun MUST be at pixel (200, 100), right of center, to leave room for Voyager's escape on the left. A body `r` AU from the Sun MUST be drawn `31·√r` px from it (Mercury 19, Venus 26, Earth 31, Mars 38, Jupiter 71, Saturn 96 px), so Saturn's whole orbit is on screen.

#### Scenario: Saturn's whole orbit is on screen
- **WHEN** Saturn is drawn at any angle
- **THEN** its center is 96 px from (200, 100) within 1 px
- **AND** its whole disk is inside 0–319 by 0–199

#### Scenario: Voyager uses the same scale
- **WHEN** Voyager is 4 AU from the Sun
- **THEN** it is drawn 62 px from (200, 100) within 1 px

### Requirement: Voyager gets gravity assists at Jupiter and Saturn
Inside Jupiter's and Saturn's spheres of influence (0.32 and 0.36 AU), at closest approach, Voyager MUST turn its planet-relative velocity by a fixed deflection angle and keep that velocity's magnitude (a patched-conic flyby). Each angle MUST lie within the hyperbolic deflections for a pass 1–20 planet radii out. Its heliocentric speed MUST rise at Jupiter.

#### Scenario: Jupiter speeds Voyager up
- **WHEN** Voyager leaves Jupiter's sphere of influence
- **THEN** its heliocentric speed is higher than when it entered

#### Scenario: Planet-relative speed is kept
- **WHEN** a flyby turn is applied
- **THEN** Voyager's speed relative to that planet is unchanged within 1%
