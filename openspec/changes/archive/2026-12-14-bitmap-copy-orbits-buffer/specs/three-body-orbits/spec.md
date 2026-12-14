## MODIFIED Requirements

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
