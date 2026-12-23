# Spec Delta

## ADDED Requirements

### Requirement: Bank 1 holds 64 turned pictures
A turned picture MUST be 24 rows of 12 bytes, top row first, each byte holding two 4-bit pixels with the high nibble on the left. Picture p, from 0 to 63, MUST be the 288 bytes at bank 1 offset `$3000 + p × 288`. A picture MUST keep its contents until something writes it.

#### Scenario: Last picture
- **GIVEN** sprite 0 is all color 9
- **WHEN** a program turns it by angle 0 into picture 63
- **THEN** bank 1 changes only within `$76E0`–`$77FF`

### Requirement: SPRTURN renders a turned sprite
JSR `$EDF4` (SPRTURN) MUST turn the sprite whose number is in A clockwise about its center by Y/256 of a full turn, write all 288 bytes of the picture whose number is in X, and return with carry clear. It MUST NOT change any sprite or other picture.

#### Scenario: No turn
- **WHEN** a program turns a sprite by angle 0
- **THEN** the picture's pixel (4, 4) is the sprite's pixel (0, 0), and (19, 19) is its pixel (15, 15)
- **AND** the picture's outer 4 rows and columns on each side are 0

#### Scenario: Quarter turn
- **GIVEN** a sprite whose only nonzero pixel is 9 at column 0, row 0
- **WHEN** a program turns it by angle 64
- **THEN** the picture's only nonzero pixel is 9 at column 19, row 4

#### Scenario: Old picture is replaced
- **GIVEN** a picture filled with `$FF`
- **WHEN** a program turns an all-zero sprite into it
- **THEN** its 288 bytes are `$00`

### Requirement: A turned pixel is the sprite pixel under its center
With C and S the cosine and sine of the angle × 256, rounded to integers, picture pixel (x, y) MUST be the sprite pixel at column floor(((2x − 23)C + (2y − 23)S) / 512 + 8) and row floor(((2y − 23)C − (2x − 23)S) / 512 + 8), or 0 when that is outside the sprite.

#### Scenario: Eighth turn
- **GIVEN** a sprite that is all color 9
- **WHEN** a program turns it by angle 32
- **THEN** the picture has 264 pixels of 9, and the rest are 0
- **AND** its row 1 has 9 at columns 11 and 12 only, and rows 0 and 23 are 0

### Requirement: TRNDRAW draws a turned picture
JSR `$EDF1` (TRNDRAW) MUST draw the picture whose number is in A on the hires bank `BANKSEL` names and return with carry clear. X in `$12`/`$13` (signed) and Y MUST be the position SPRDRAW would take for the unturned sprite, so the picture's top-left pixel is 4 columns left of it and 4 rows above. The X register MUST give the palette row and flips as for SPRDRAW, and color 0 MUST leave the page as it was.

#### Scenario: Same place as the sprite
- **GIVEN** a sprite turned by angle 0
- **WHEN** a program draws the picture with TRNDRAW, and on the other page the sprite with SPRDRAW, with the same registers and position
- **THEN** both pages gain the same pixels

#### Scenario: Mirrored
- **GIVEN** a picture whose only nonzero pixel is 9 at column 19, row 4
- **WHEN** a program draws it at (100, 50) with the X register `$21`
- **THEN** pixel (100, 50) is `$29` and no other pixel changes

### Requirement: TRNDRAW clips at every edge
Y values 237 to 255 MUST mean rows -19 to -1. TRNDRAW MUST draw exactly the pixels, after flipping, that fall on the page, and nothing when none do.

#### Scenario: Top-left corner
- **WHEN** a program draws a picture, not flipped, at column -4 and Y = 253
- **THEN** pixel (0, 0) is the picture's pixel at column 8, row 7
- **AND** exactly the picture's last 16 columns and 17 rows are drawn

#### Scenario: Last row
- **WHEN** a program draws a picture, not flipped, at (100, 203)
- **THEN** exactly its first row is drawn, on row 199

#### Scenario: Off the page
- **WHEN** a program draws a picture at column -20, at column 324, at Y = 204 or at Y = 236
- **THEN** no pixel changes

### Requirement: Bad numbers are refused when turning
SPRTURN MUST return with carry set, and change no bank, for a sprite above 31 or a picture above 63. TRNDRAW MUST do the same for a picture above 63.

#### Scenario: One past the end
- **WHEN** a program calls SPRTURN with sprite 32, SPRTURN with picture 64, and TRNDRAW with picture 64
- **THEN** carry is set each time
- **AND** banks 1, 2 and 3 are unchanged

### Requirement: Turning calls leave other state alone
SPRTURN and TRNDRAW MUST leave RAMRD, RAMWRT, PAGE2 and `BANKSEL` as they were, work whatever those are, and return with `$0A`–`$FF` in zero page as they found them. TRNDRAW MUST change nothing when `BANKSEL` does not name bank 2 or 3.

#### Scenario: Window switched on
- **GIVEN** RAMRD and RAMWRT are on
- **WHEN** a program calls SPRTURN
- **THEN** the picture is the same as with them off, and main memory `$0200`–`$CFFF` outside the I/O page is unchanged

### Requirement: Turning has a time limit
SPRTURN MUST take at most 100,000 cycles at any angle, and TRNDRAW at most 700 cycles, clipped, flipped or neither.

#### Scenario: Slowest angle
- **WHEN** a program turns a sprite by each of the 256 angles
- **THEN** every call returns within 100,000 cycles
