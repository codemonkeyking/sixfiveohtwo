# Spec Delta

## MODIFIED Requirements

### Requirement: FOVAL fills a clipped oval on aux
JSR `$FF00` MUST fill an axis-aligned oval whose center is `$12`/`$13` (signed X) and Y (row, 0–255), horizontal radius `$18`, vertical radius `$1A` (each 0–255; `$19` is ignored), and color A. It MUST set exactly the on-screen pixels at offsets (dx, dy) from the center with dx²·ry² + dy²·rx² ≤ rx²·ry², |dx| ≤ rx and |dy| ≤ ry, as palette indexes in the hires bank `BANKSEL` names. A zero radius MUST therefore give a straight line or one pixel, and equal radii a disk.

#### Scenario: Disk at origin is visible
- **GIVEN** a computer with kernal loaded
- **AND** `$12`/`$13` are `$10 $00`
- **AND** Y is `$10`
- **AND** `$18`/`$19` are `$03 $00`
- **AND** `$1A` is `$03`
- **AND** A is `$0E`
- **WHEN** the program JSRs `$FF00`
- **THEN** bank 2 `[16 × 320 + 16]` is `$0E`

#### Scenario: Corners of the box stay clear
- **GIVEN** the same disk of radius 3 at (16, 16)
- **WHEN** the program JSRs `$FF00`
- **THEN** pixel (19, 16) is `$0E`
- **AND** pixel (19, 19) is unchanged

#### Scenario: Off-screen pixels are skipped
- **GIVEN** a computer with kernal loaded
- **AND** `$12`/`$13` are `$00 $00`
- **AND** Y is `$00`
- **AND** `$18`/`$19` are `$05 $00`
- **AND** `$1A` is `$05`
- **AND** A is `$01`
- **WHEN** the program JSRs `$FF00`
- **THEN** bank 2 offset 0 is `$01`
- **AND** no write occurs at a negative X

## ADDED Requirements

### Requirement: OVAL outlines an oval
JSR `$E3F1` (OVAL) MUST take FOVAL's arguments and set exactly those pixels of the FOVAL shape that have at least one of their four neighbors outside the shape. Clipping MUST NOT add an edge along the side of the screen.

#### Scenario: Circle
- **WHEN** a program calls OVAL at (100, 100) with both radii 20
- **THEN** pixels (80, 100), (120, 100), (100, 80) and (100, 120) are set
- **AND** pixel (100, 100) is unchanged

#### Scenario: Partly off screen
- **WHEN** a program calls OVAL at (0, 100) with both radii 20
- **THEN** pixel (20, 100) is set
- **AND** pixel (0, 100) is unchanged

### Requirement: RECT and FRECT draw a rectangle from two corners
JSR `$E3F7` (FRECT) MUST fill, in color A, the rectangle with opposite corners (`$12`/`$13`, Y) and (`$14`/`$15`, `$16`), both included and in either order. JSR `$E3F4` (RECT) MUST set only its first and last row and column. X MUST be signed and Y 0–255.

#### Scenario: Filled
- **WHEN** a program calls FRECT with corners (30, 40) and (10, 20)
- **THEN** exactly the 21 by 21 pixels from (10, 20) to (30, 40) hold the color

#### Scenario: Outline
- **WHEN** a program calls RECT with corners (10, 20) and (30, 40)
- **THEN** exactly the 80 pixels on the border of that square hold the color

#### Scenario: Clipped outline
- **WHEN** a program calls RECT with corners (-5, 20) and (30, 40)
- **THEN** pixels (0, 20) and (30, 30) are set
- **AND** pixel (0, 30) is unchanged

### Requirement: POLY outlines a polygon
JSR `$E3FA` (POLY) MUST join the Y points of the table at `$16`/`$17` in order, and the last to the first, in color A. A point is a signed 16-bit X then a signed 16-bit Y, low byte first, each from -4096 to 4095. Each side MUST have the pixels LINE would draw on an unbounded page, less those off screen. One point MUST draw one pixel, and none MUST draw nothing.

#### Scenario: Triangle
- **WHEN** a program calls POLY with (10, 10), (50, 10) and (10, 50)
- **THEN** the page equals one drawn with three LINE calls

#### Scenario: A corner off screen
- **WHEN** a program calls POLY with (100, -50), (150, 50) and (50, 50)
- **THEN** the side from (50, 50) to (150, 50) is drawn
- **AND** the visible parts of the other two sides are drawn

### Requirement: FPOLY fills a polygon by the even-odd rule
JSR `$E3FD` (FPOLY) MUST take POLY's arguments, plus the address in `$18`/`$19` of a work area of 16 bytes per point. It MUST set the pixels POLY sets and every on-screen pixel inside the polygon by the even-odd rule, and no others. The polygon MAY be concave or cross itself.

#### Scenario: Concave
- **WHEN** a program calls FPOLY with (10, 10), (50, 10), (50, 50), (30, 20) and (10, 50)
- **THEN** pixel (15, 30) is set
- **AND** pixel (30, 40) is unchanged

#### Scenario: Five-pointed star
- **WHEN** a program fills a star drawn as five crossing lines
- **THEN** its points are filled
- **AND** its middle is unchanged

### Requirement: FPOLY refuses too many points
FPOLY MUST return with carry clear when it has drawn. With more than 16 points it MUST return with carry set and change neither the page nor the work area.

#### Scenario: Seventeen points
- **WHEN** a program calls FPOLY with Y = 17
- **THEN** carry is set
- **AND** no pixel changes

### Requirement: Shapes leave other state alone
FOVAL, OVAL, RECT, FRECT, POLY and FPOLY MUST write only the hires bank `BANKSEL` names, and MUST change nothing when it does not name bank 2 or 3. They MUST leave RAMRD, RAMWRT, PAGE2 and `BANKSEL` as they were. In zero page they MUST change only `$00`–`$09`, `$12`–`$23` and `$2F`.

#### Scenario: Drawing on page 2
- **GIVEN** `BANKSEL` is `$03`
- **WHEN** a program calls each shape
- **THEN** bank 3 changes and bank 2 and the text bank do not

#### Scenario: Zero page is kept
- **WHEN** a program calls each shape
- **THEN** `$0A`–`$11`, `$24`–`$2E` and `$30`–`$FF` are unchanged

### Requirement: Filled shapes are drawn by rows
FOVAL with both radii 40 MUST take at most 60,000 cycles. FRECT MUST take at most 1,500 cycles for any size.

#### Scenario: Disk of radius 40
- **WHEN** a program calls FOVAL at (160, 100) with both radii 40
- **THEN** it returns within 60,000 cycles

#### Scenario: Whole page
- **WHEN** a program calls FRECT from (0, 0) to (319, 199)
- **THEN** it returns within 1,500 cycles
