# Spec Delta

## MODIFIED Requirements

### Requirement: Orbits example maps three bodies onto the bitmap
`examples/orbits.asm` MUST `.include` `include/kernal.asm`, JSR GRAPH, SETPAL distinct colors, and draw on two hires pages. Once, it MUST clear page 2 (bank 3) and draw the Sun there. Each frame it MUST plot Voyager 2's new position on page 2, JSR BCOPY to copy page 2 over page 1 (bank 2), and FOVAL Earth, Mars, Jupiter, Saturn, Uranus and Neptune on page 1, with `BANKSEL` 3 while drawing on page 2 and 2 while drawing on page 1. It MUST NOT draw Mercury or Venus. It MUST NOT BCLS per frame.

#### Scenario: First frame paints the Sun on aux
- **GIVEN** a computer with kernal loaded
- **WHEN** `examples/orbits.asm` has run through its first frame
- **THEN** bank 2 pixel (100, 100) is the Sun palette index
- **AND** bank 3 pixel (100, 100) is the Sun palette index

#### Scenario: Bodies differ in size
- **GIVEN** a computer with kernal loaded
- **WHEN** `examples/orbits.asm` has drawn one frame
- **THEN** the Sun disk covers more bank 2 pixels than Jupiter
- **AND** Jupiter covers more than Earth

#### Scenario: Planets are not left on page 2
- **WHEN** `examples/orbits.asm` has drawn two frames
- **THEN** no bank 3 pixel holds Jupiter's palette index

#### Scenario: Inner planets are gone
- **WHEN** `examples/orbits.asm` has drawn one frame
- **THEN** no bank 2 pixel holds the Mercury or Venus palette index
- **AND** Uranus and Neptune each cover at least one bank 2 pixel

### Requirement: Voyager follows the 1977 mission timeline
`examples/orbits.asm` MUST move Voyager 2 by fixed-point integration of the Sun's gravity on a heliocentric position and velocity, starting at Earth on 1977-08-20 with a fixed launch velocity, timed by the mission clock in Earth years. Voyager MUST pass within 0.05 AU of Jupiter between 1.84 and 1.94 years (real: 1.89), of Saturn between 3.97 and 4.07 years (real: 4.02), of Uranus between 8.38 and 8.48 years (real: 8.43), and of Neptune between 11.96 and 12.06 years (real: 12.01).

#### Scenario: Voyager meets Jupiter
- **WHEN** the mission clock runs from 1.84 to 1.94 years
- **THEN** Voyager comes within 0.05 AU of Jupiter
- **AND** its pixel comes within Jupiter's disk radius plus 1 px of Jupiter's center

#### Scenario: Voyager meets Saturn
- **WHEN** the mission clock runs from 3.97 to 4.07 years
- **THEN** Voyager comes within 0.05 AU of Saturn
- **AND** its pixel comes within Saturn's disk radius plus 1 px of Saturn's center

#### Scenario: Voyager meets Uranus
- **WHEN** the mission clock runs from 8.38 to 8.48 years
- **THEN** Voyager comes within 0.05 AU of Uranus
- **AND** its pixel comes within Uranus's disk radius plus 1 px of Uranus's center

#### Scenario: Voyager meets Neptune
- **WHEN** the mission clock runs from 11.96 to 12.06 years
- **THEN** Voyager comes within 0.05 AU of Neptune
- **AND** its pixel comes within Neptune's disk radius plus 1 px of Neptune's center

#### Scenario: Slow outer planets keep their periods
- **WHEN** a model of Uranus's and Neptune's phase steps runs for one full orbit
- **THEN** each takes 84.01 and 164.8 Earth years within 0.5%

## ADDED Requirements

### Requirement: Planets move at their real periods
In `examples/orbits.asm` planets MUST move on circles at their real periods from their 1977-08-20 longitudes.

#### Scenario: The first day
- **WHEN** the mission clock is 0
- **THEN** each planet is drawn at its longitude of 1977-08-20

### Requirement: Disks show which body is larger
In `examples/orbits.asm` the Sun MUST use a larger FOVAL radius than Jupiter, and Jupiter larger than Earth.

#### Scenario: Radii in order
- **WHEN** a reader compares the FOVAL radii in `examples/orbits.asm`
- **THEN** that of the Sun is larger than that of Jupiter, and that of Jupiter larger than that of Earth

### Requirement: Orbits example says what it draws
The file `examples/orbits.asm` MUST comment what it draws and why.

#### Scenario: A reader opens the example
- **WHEN** a reader opens `examples/orbits.asm`
- **THEN** its comments say what is drawn and why

### Requirement: The planets Voyager meets keep their periods
Jupiter's, Saturn's, Uranus's and Neptune's periods MUST match 11.86, 29.46, 84.01 and 164.8 Earth years to within 0.5%.

#### Scenario: Jupiter and Saturn keep their periods
- **WHEN** a model of Jupiter's and Saturn's phase steps runs for one full orbit
- **THEN** each takes 11.86 and 29.46 Earth years within 0.5%
