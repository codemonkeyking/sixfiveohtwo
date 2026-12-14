## MODIFIED Requirements

### Requirement: Orbits example maps three bodies onto the bitmap
`examples/orbits.asm` MUST `.include` `include/kernal.asm`, JSR GRAPH, SETPAL distinct colors, and draw on two hires pages. Once, it MUST clear page 2 (bank 3) and draw the Sun there. Each frame it MUST plot Voyager 2's new position on page 2, JSR BCOPY to copy page 2 over page 1 (bank 2), and FOVAL Earth, Mars, Jupiter, Saturn, Uranus and Neptune on page 1, with `BANKSEL` 3 while drawing on page 2 and 2 while drawing on page 1. It MUST NOT draw Mercury or Venus. It MUST NOT BCLS per frame. Planets MUST move on circles at their real periods from their 1977-08-20 longitudes. The Sun MUST use a larger FOVAL radius than Jupiter, and Jupiter larger than Earth. The file MUST comment what it draws and why.

#### Scenario: First frame paints the Sun on aux
- **GIVEN** a computer with kernal loaded
- **WHEN** `examples/orbits.asm` has run through its first frame
- **THEN** bank 2 pixel (200, 100) is the Sun palette index
- **AND** bank 3 pixel (200, 100) is the Sun palette index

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
`examples/orbits.asm` MUST move Voyager 2 by fixed-point integration of the Sun's gravity on a heliocentric position and velocity, starting at Earth on 1977-08-20 with a fixed launch velocity, timed by the mission clock in Earth years. Voyager MUST pass within 0.05 AU of Jupiter between 1.84 and 1.94 years (real: 1.89), of Saturn between 3.97 and 4.07 years (real: 4.02), of Uranus between 8.38 and 8.48 years (real: 8.43), and of Neptune between 11.96 and 12.06 years (real: 12.01). Jupiter's, Saturn's, Uranus's and Neptune's periods MUST match 11.86, 29.46, 84.01 and 164.8 Earth years to within 0.5%.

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

### Requirement: Planets are drawn at half alpha over the trail
`examples/orbits.asm` MUST SETPAL the Earth, Mars, Jupiter, Saturn, Uranus and Neptune colors with alpha `$80`, and the Sun, Voyager and background colors with alpha 255. It MUST draw the planets on hires page 1 after BCOPY has copied the Sun and Voyager's trail from page 2, so the shown picture blends each planet pixel half with what page 2 holds at that pixel.

#### Scenario: The trail shows through a planet
- **GIVEN** `examples/orbits.asm` has run to Voyager's Jupiter encounter
- **AND** a pixel of Jupiter's disk is Jupiter's color on page 1 and Voyager's color on page 2
- **WHEN** the bitmap is rasterized
- **THEN** that pixel is the average of Jupiter's and Voyager's palette colors within 2 per channel

#### Scenario: A planet over black is dim
- **GIVEN** `examples/orbits.asm` has drawn a frame
- **AND** the bank 3 pixel under Mars's center is index 0
- **WHEN** the bitmap is rasterized
- **THEN** the pixel at Mars's center is half of Mars's palette color within 2 per channel

#### Scenario: The Sun and trail stay opaque
- **GIVEN** `examples/orbits.asm` has drawn a frame
- **WHEN** the bitmap is rasterized
- **THEN** the pixel at (200, 100) is exactly the Sun's palette color

## REMOVED Requirements

### Requirement: Orbits draws distances on a square-root scale
**Reason**: The scale changes from `31·√r` to `17·√r` to fit Neptune.
**Migration**: See "Orbits draws distances to Neptune on a square-root scale".

### Requirement: Voyager leaves Saturn at a steady speed
**Reason**: Voyager 2 now goes on to Uranus and Neptune; the steady coast starts after Neptune.
**Migration**: See "Voyager leaves Neptune at a steady speed".

### Requirement: Voyager gets gravity assists at Jupiter and Saturn
**Reason**: Voyager 2 gets assists at four planets.
**Migration**: See "Voyager gets gravity assists at the four giant planets".

## ADDED Requirements

### Requirement: Voyager leaves Neptune at a steady speed
After Neptune, Voyager MUST coast outward under the Sun's gravity at a heliocentric speed of 3.2 AU per year (about 15 km/s) within 15%, never moving more than 1 px between frames while it is on screen. The trail MUST be the path Voyager has plotted on page 2, one pixel per frame from launch through at least 13 years, with no stored point list. A frame at 12.5 years MUST cost within 5% of a frame at launch.

#### Scenario: Steady outbound speed after Neptune
- **WHEN** the mission clock reaches 12.5 years
- **THEN** Voyager's heliocentric speed is 3.2 AU per year within 15%
- **AND** its distance from the Sun is growing

#### Scenario: No jump when the frame count passes 255 or 4095
- **WHEN** the program steps through every frame up to 12.5 years
- **THEN** Voyager's pixel never moves more than 1 px between two frames while it is on screen

#### Scenario: Trail covers the whole tour
- **WHEN** the mission clock reaches 12.5 years
- **THEN** bank 3 holds Voyager's color within 2 px of its launch position and of each of its four encounters

#### Scenario: Frame cost does not grow with the trail
- **WHEN** the program has run to 12.5 years
- **THEN** a frame costs within 5% of the cycles of the second frame

### Requirement: Voyager gets gravity assists at the four giant planets
Inside the spheres of influence of Jupiter, Saturn, Uranus and Neptune, at closest approach, Voyager MUST turn its planet-relative velocity by a fixed deflection angle for that planet and keep that velocity's magnitude (a patched-conic flyby). Each angle MUST lie within the hyperbolic deflections for a pass 1–20 planet radii out. Its heliocentric speed MUST rise at Jupiter and Saturn.

#### Scenario: Jupiter and Saturn speed Voyager up
- **WHEN** Voyager leaves Jupiter's, then Saturn's, sphere of influence
- **THEN** its heliocentric speed is higher than when it entered that sphere

#### Scenario: Planet-relative speed is kept
- **WHEN** a flyby turn is applied at any of the four planets
- **THEN** Voyager's speed relative to that planet is unchanged within 1%

#### Scenario: Each planet turns Voyager once
- **WHEN** the program runs to 12.5 years
- **THEN** exactly four flyby turns were applied, one per planet

### Requirement: Orbits draws distances to Neptune on a square-root scale
The Sun MUST be at pixel (200, 100), right of center, to leave room for Voyager's escape on the left. A body `r` AU from the Sun MUST be drawn `17·√r` px from it (Earth 17, Mars 21, Jupiter 39, Saturn 52, Uranus 74, Neptune 93 px), so Neptune's whole orbit is on screen.

#### Scenario: Neptune's whole orbit is on screen
- **WHEN** Neptune is drawn at any angle
- **THEN** its center is 93 px from (200, 100) within 1 px
- **AND** its whole disk is inside 0–319 by 0–199

#### Scenario: Voyager uses the same scale out to Neptune
- **WHEN** Voyager is 16 AU from the Sun
- **THEN** it is drawn 68 px from (200, 100) within 1 px
