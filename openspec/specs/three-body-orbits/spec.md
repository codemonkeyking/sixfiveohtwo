# three-body-orbits Specification

## Purpose

Shows the Sun, Earth through Neptune, and Voyager 2 flying by gravity past the four giant planets, in 2D on the 320×200 aux bitmap with disks large enough to see, clipped to the plane.

## Requirements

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

### Requirement: Orbits yields the host each frame and restores text
After each frame the program MUST BRK. When KEYLAT is non-zero it MUST JSR TEXT then RTS so `six` can exit.

#### Scenario: KEYLAT ends the demo
- **GIVEN** a computer with kernal loaded
- **AND** `examples/orbits.asm` is in the frame loop
- **WHEN** KEYLAT is non-zero at the BRK
- **THEN** `$28` is `$00` after TEXT
- **AND** the program returns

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
- **THEN** the pixel at (100, 100) is exactly the Sun's palette color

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
The view MUST be turned 90 degrees clockwise, so what was up on the screen is right, and the Sun MUST be at pixel (100, 100), left of center, so Neptune's whole orbit still fits and Voyager's escape has the width of the screen to the right. A body `r` AU from the Sun MUST be drawn `17·√r` px from it (Earth 17, Mars 21, Jupiter 39, Saturn 52, Uranus 74, Neptune 93 px), so Neptune's whole orbit is on screen.

#### Scenario: Neptune's whole orbit is on screen
- **WHEN** Neptune is drawn at any angle
- **THEN** its center is 93 px from (100, 100) within 1 px
- **AND** its whole disk is inside 0–319 by 0–199

#### Scenario: Voyager uses the same scale out to Neptune
- **WHEN** Voyager is 16 AU from the Sun
- **THEN** it is drawn 68 px from (100, 100) within 1 px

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

### Requirement: Voyager's escape runs to the right
After Neptune, Voyager MUST move to the right of the Sun on the screen, so more of its path shows before it leaves the bitmap.

#### Scenario: Voyager passes Neptune heading right
- **WHEN** the mission clock reaches 13 years
- **THEN** Voyager's pixel is to the right of the Sun
- **AND** Voyager's pixel is on screen

#### Scenario: Voyager stays on screen longer
- **WHEN** the mission clock reaches 20 years
- **THEN** Voyager's pixel is still on screen

### Requirement: The timer keeps the pace
Each frame of `examples/orbits.asm` MUST take 107,000 cycles, give or take 1 percent, by the interval timer and not by the time its drawing takes, so that 575 frames, one Earth year, last a minute.

#### Scenario: Frames with and without a label
- **WHEN** a frame draws the label of a flyby, and another only the planets
- **THEN** both take the same time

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
