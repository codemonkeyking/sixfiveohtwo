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
