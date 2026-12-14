# three-body-orbits Specification

## Purpose

Shows a 2D Sun–Earth–Jupiter gravity toy on the 320×200 aux bitmap with disks large enough to see, clipped to the plane.

## Requirements

### Requirement: Orbits example maps three bodies onto the bitmap
`examples/orbits.asm` MUST `.include` `include/kernal.asm`, JSR GRAPH, SETPAL distinct colors, and draw on two hires pages. Once, it MUST clear page 2 (bank 3) and draw the Sun there. Each frame it MUST plot Voyager 1's new position on page 2, JSR BCOPY to copy page 2 over page 1 (bank 2), and FOVAL Mercury through Saturn on page 1, with `BANKSEL` 3 while drawing on page 2 and 2 while drawing on page 1. It MUST NOT BCLS per frame. Planets MUST move on circles at their real periods from their 1977-09-05 longitudes. The Sun MUST use a larger FOVAL radius than Jupiter, and Jupiter larger than Earth. The file MUST comment what it draws and why.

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

### Requirement: Orbits yields the host each frame and restores text
After each frame the program MUST BRK. When KEYLAT is non-zero it MUST JSR TEXT then RTS so `go65` can exit.

#### Scenario: KEYLAT ends the demo
- **GIVEN** a computer with kernal loaded
- **AND** `examples/orbits.asm` is in the frame loop
- **WHEN** KEYLAT is non-zero at the BRK
- **THEN** `$28` is `$00` after TEXT
- **AND** the program returns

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
After Saturn, Voyager MUST coast outward under the Sun's gravity at a heliocentric speed of 3.6 AU per year (about 17 km/s) within 15%, never moving more than 1 px between frames while it is on screen. The trail MUST be the path Voyager has plotted on page 2, one pixel per frame from launch through at least 4 years, with no stored point list. A frame at 3.5 years MUST cost within 5% of a frame at launch.

#### Scenario: Steady outbound speed after Saturn
- **WHEN** the mission clock reaches 3.5 years
- **THEN** Voyager's heliocentric speed is 3.6 AU per year within 15%
- **AND** its distance from the Sun is growing

#### Scenario: No jump when the frame count passes 255
- **WHEN** the program steps through every frame up to 3.5 years, including frame 255 to 256
- **THEN** Voyager's pixel never moves more than 1 px between two frames while it is on screen

#### Scenario: Trail covers the cruise to Saturn
- **WHEN** the mission clock reaches 3.5 years
- **THEN** bank 3 holds Voyager's color within 2 px of its launch position, of its Jupiter encounter, and of its Saturn encounter

#### Scenario: Frame cost does not grow with the trail
- **WHEN** the program has run to 3.5 years
- **THEN** a frame costs within 5% of the cycles of the second frame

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

### Requirement: Planets are drawn at half alpha over the trail
`examples/orbits.asm` MUST SETPAL the Mercury, Venus, Earth, Mars, Jupiter and Saturn colors with alpha `$80`, and the Sun, Voyager and background colors with alpha 255. It MUST draw the planets on hires page 1 after BCOPY has copied the Sun and Voyager's trail from page 2, so the shown picture blends each planet pixel half with what page 2 holds at that pixel.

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
