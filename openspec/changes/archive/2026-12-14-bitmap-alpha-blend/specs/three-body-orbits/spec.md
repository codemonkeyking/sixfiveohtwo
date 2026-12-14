## ADDED Requirements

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
