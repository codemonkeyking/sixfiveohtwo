# three-body-orbits Specification

## Purpose

Shows a 2D Sun–Earth–Jupiter gravity toy on the 320×200 aux bitmap with disks large enough to see, clipped to the plane.

## Requirements

### Requirement: Orbits example maps three bodies onto the bitmap
`examples/orbits.asm` MUST `.include` `include/kernal.asm`, JSR GRAPH, SETPAL distinct Sun/Earth/Jupiter colors, and each frame BCLS then FOVAL the three bodies on hires page 1 (bank 2). Positions MUST be Newtonian 2D (pairwise `GM/r²` toward each other) in a fixed-point format, then mapped so every plotted pixel is in 0–319 and 0–199. Sun MUST use a larger FOVAL radius than Jupiter, and Jupiter larger than Earth. The file MUST comment what it draws.

#### Scenario: First frame paints the Sun on aux
- **GIVEN** a computer with kernal loaded
- **WHEN** `examples/orbits.asm` has run through the first BCLS and Sun FOVAL
- **THEN** some bank 2 pixel in 0–63999 is the Sun palette index
- **AND** that pixel’s X is 0–319 and Y is 0–199

#### Scenario: Bodies differ in size
- **GIVEN** a computer with kernal loaded
- **WHEN** `examples/orbits.asm` has drawn one frame
- **THEN** the Sun disk covers more bank 2 pixels than Jupiter
- **AND** Jupiter covers more than Earth

### Requirement: Orbits yields the host each frame and restores text
After each frame the program MUST BRK. When KEYLAT is non-zero it MUST JSR TEXT then RTS so `go65` can exit.

#### Scenario: KEYLAT ends the demo
- **GIVEN** a computer with kernal loaded
- **AND** `examples/orbits.asm` is in the frame loop
- **WHEN** KEYLAT is non-zero at the BRK
- **THEN** `$28` is `$00` after TEXT
- **AND** the program returns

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
