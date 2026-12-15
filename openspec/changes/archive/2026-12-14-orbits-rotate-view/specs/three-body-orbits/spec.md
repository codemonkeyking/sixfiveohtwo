# Spec Delta

## MODIFIED Requirements

### Requirement: Orbits example maps three bodies onto the bitmap
`examples/orbits.asm` MUST `.include` `include/kernal.asm`, JSR GRAPH, SETPAL distinct colors, and draw on two hires pages. Once, it MUST clear page 2 (bank 3) and draw the Sun there. Each frame it MUST plot Voyager 2's new position on page 2, JSR BCOPY to copy page 2 over page 1 (bank 2), and FOVAL Earth, Mars, Jupiter, Saturn, Uranus and Neptune on page 1, with `BANKSEL` 3 while drawing on page 2 and 2 while drawing on page 1. It MUST NOT draw Mercury or Venus. It MUST NOT BCLS per frame. Planets MUST move on circles at their real periods from their 1977-08-20 longitudes. The Sun MUST use a larger FOVAL radius than Jupiter, and Jupiter larger than Earth. The file MUST comment what it draws and why.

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

### Requirement: Orbits draws distances to Neptune on a square-root scale
The view MUST be turned 90 degrees clockwise, so what was up on the screen is right, and the Sun MUST be at pixel (100, 100), left of center, so Neptune's whole orbit still fits and Voyager's escape has the width of the screen to the right. A body `r` AU from the Sun MUST be drawn `17·√r` px from it (Earth 17, Mars 21, Jupiter 39, Saturn 52, Uranus 74, Neptune 93 px), so Neptune's whole orbit is on screen.

#### Scenario: Neptune's whole orbit is on screen
- **WHEN** Neptune is drawn at any angle
- **THEN** its center is 93 px from (100, 100) within 1 px
- **AND** its whole disk is inside 0–319 by 0–199

#### Scenario: Voyager uses the same scale out to Neptune
- **WHEN** Voyager is 16 AU from the Sun
- **THEN** it is drawn 68 px from (100, 100) within 1 px

## ADDED Requirements

### Requirement: Voyager's escape runs to the right
After Neptune, Voyager MUST move to the right of the Sun on the screen, so more of its path shows before it leaves the bitmap.

#### Scenario: Voyager passes Neptune heading right
- **WHEN** the mission clock reaches 13 years
- **THEN** Voyager's pixel is to the right of the Sun
- **AND** Voyager's pixel is on screen

#### Scenario: Voyager stays on screen longer
- **WHEN** the mission clock reaches 20 years
- **THEN** Voyager's pixel is still on screen
