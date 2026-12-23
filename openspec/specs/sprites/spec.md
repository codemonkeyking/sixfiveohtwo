# sprites Specification

## Purpose

Gives 6502 programs 16×16 pictures of 15 colors stored in text bank 1, with kernal calls to write them and to draw them on a hires page over a background.

## Requirements

### Requirement: Bank 1 holds 32 packed sprites
A sprite MUST be 16 rows of 8 bytes, top row first. Each byte MUST hold two pixels of 4 bits, the high nibble on the left. Sprite n, from 0 to 31, MUST be the 128 bytes at bank 1 offset `$2000 + n × 128`. A sprite MUST keep its contents until something writes it.

#### Scenario: Last sprite
- **GIVEN** sprite 31 is empty
- **WHEN** a program writes color 7 to its bottom-right pixel
- **THEN** bank 1 offset `$2FFF` is `$07`

### Requirement: SPRPUT writes a whole sprite
JSR `$EDF7` (SPRPUT) MUST copy 128 bytes from the main-memory address in `$16`/`$17` to the sprite whose number is in A, and return with carry clear. It MUST read main memory whatever RAMRD is.

#### Scenario: Write sprite 3
- **GIVEN** 128 bytes at main `$3000`
- **WHEN** a program calls SPRPUT with A = 3 and `$16`/`$17` = `$3000`
- **THEN** bank 1 `$2180`–`$21FF` holds those bytes
- **AND** the rest of bank 1 is unchanged

### Requirement: SPRPLOT writes one pixel of a sprite
JSR `$EDFA` (SPRPLOT) MUST store the low 4 bits of A in the sprite whose number is in X, at pixel Y, where Y is row × 16 + column. It MUST change no other pixel, including the one that shares the byte, and return with carry clear.

#### Scenario: One pixel
- **GIVEN** bank 1 offset `$211A` is `$12`
- **WHEN** a program calls SPRPLOT with A = 9, X = 2 and Y = `$35`
- **THEN** bank 1 offset `$211A` is `$19`
- **AND** no other byte of bank 1 changes

### Requirement: SPRDRAW draws a sprite on a hires page
JSR `$EDFD` (SPRDRAW) MUST draw the sprite whose number is in A on the hires bank `BANKSEL` names, with its top-left pixel at X in `$12`/`$13` and row Y, and return with carry clear. A pixel of color n MUST be written as the palette row in bits 7–4 of the X register × 16 + n. Pixels of color 0 MUST leave the page as it was. The sprite itself MUST NOT change.

#### Scenario: Over a background
- **GIVEN** a page filled with 5, and a sprite whose first pixel is 0 and whose other pixels are 9
- **WHEN** a program draws it at (100, 50) with the X register `$20`
- **THEN** pixel (100, 50) is 5
- **AND** pixels (101, 50) and (115, 65) are `$29`
- **AND** pixels (116, 50) and (100, 66) are 5

#### Scenario: On page 2
- **GIVEN** `BANKSEL` is `$03`
- **WHEN** a program draws a sprite
- **THEN** bank 3 changes and bank 2 does not

### Requirement: SPRDRAW flips a sprite
With bit 0 of the X register set, SPRDRAW MUST draw the sprite mirrored left to right, and with bit 1 set, top to bottom. Bits 2 and 3 MUST be ignored.

#### Scenario: Both ways
- **GIVEN** a sprite whose only nonzero pixel is 9 at column 2, row 1
- **WHEN** a program draws it at (100, 50) with the X register `$03`
- **THEN** pixel (113, 64) is 9 and no other pixel changes

### Requirement: SPRDRAW clips at every edge
The position in `$12`/`$13` MUST be signed 16-bit. Y values 241 to 255 MUST mean rows -15 to -1, so that a sprite can enter from the top. SPRDRAW MUST draw exactly the pixels, after flipping, that fall on the page, and nothing when none do.

#### Scenario: Top-left corner
- **WHEN** a program draws a sprite, not flipped, at column -4 and Y = 253
- **THEN** pixel (0, 0) is the sprite's pixel at column 4, row 3
- **AND** exactly the sprite's last 12 columns and 13 rows are drawn

#### Scenario: Flipped at the left edge
- **WHEN** a program draws a sprite mirrored left to right at column -3 and Y = 50
- **THEN** pixel (0, 50) is the sprite's pixel at column 12, row 0

#### Scenario: Bottom-right corner
- **WHEN** a program draws a sprite, not flipped, at (310, 190)
- **THEN** exactly its first 10 columns and 10 rows are drawn

#### Scenario: Off the page
- **WHEN** a program draws a sprite at column -16, at column 320, at Y = 200 or at Y = 240
- **THEN** no pixel changes

### Requirement: A bad sprite number is refused
SPRPUT, SPRPLOT and SPRDRAW MUST return with carry set, and change no bank, when the sprite number is above 31.

#### Scenario: Sprite 32
- **WHEN** a program calls each entry with sprite 32
- **THEN** carry is set each time
- **AND** banks 1, 2 and 3 are unchanged

### Requirement: Sprite calls leave other state alone
The three entries MUST leave RAMRD, RAMWRT, PAGE2 and `BANKSEL` as they were, and in zero page MUST change only `$00`–`$09`. SPRDRAW MUST change nothing when `BANKSEL` does not name bank 2 or 3.

#### Scenario: Position is kept
- **WHEN** a program calls SPRDRAW
- **THEN** `$0A`–`$FF` in zero page are unchanged

#### Scenario: Text bank selected
- **GIVEN** `BANKSEL` is `$01`
- **WHEN** a program calls SPRDRAW
- **THEN** no bank changes

### Requirement: Drawing a sprite is fast
SPRDRAW MUST take at most 600 cycles, clipped, flipped or neither.

#### Scenario: Clipped and flipped sprite
- **WHEN** a program draws a sprite flipped both ways at column -3 and Y = 253
- **THEN** SPRDRAW returns within 600 cycles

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
