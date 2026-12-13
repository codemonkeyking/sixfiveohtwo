# kernal-bitmap Specification

## Purpose

Gives 6502 programs an Apple IIe–style aux bank for 320×200 8 bpp (256 palette indexes) and kernal calls to show, clear, and plot that plane with HGR origin at the top-left.

## Requirements

### Requirement: GRAPH selects bitmap and TEXT selects text
JSR `$FFC3` MUST store `$01` at `$28` and RTS. JSR `$FFC0` MUST store `$00` at `$28` and RTS. After computer create, `$28` MUST be `$00`. Neither call MUST write aux pixels, glyph RAM, or the palette.

#### Scenario: GRAPH then TEXT
- **GIVEN** a computer with kernal loaded
- **WHEN** the program JSRs `$FFC3` then `$FFC0`
- **THEN** memory `$28` is `$00`

### Requirement: Soft switches select aux writes and reads in the bitmap window
A write to `$D005` MUST send later stores in `$2000`–`$9FFF` to the aux bank. A write to `$D004` MUST send them to main. A write to `$D003` MUST read that window from aux; `$D002` MUST read main. After create, all four MUST behave as main. ZP `$0000`–`$01FF` MUST stay on main.

#### Scenario: RAMWRT hits aux not main
- **GIVEN** a computer with kernal loaded
- **AND** the program has written `$D005`
- **WHEN** it stores `$AA` at `$2000`
- **THEN** aux offset 0 is `$AA`
- **AND** main `$2000` is unchanged

#### Scenario: RAMWRT off leaves main
- **GIVEN** a computer with kernal loaded
- **WHEN** it stores `$BB` at `$2000`
- **THEN** main `$2000` is `$BB`

### Requirement: PAGE2 selects the high half of the aux plane
A write to `$D055` MUST map window address `$2000` to aux offset 32768. A write to `$D054` MUST map `$2000` to aux offset 0. Offset 63999 MUST be window `$2000 + (63999 − 32768)` with PAGE2 on.

#### Scenario: High page origin
- **GIVEN** a computer with kernal loaded
- **AND** the program has written `$D005` and `$D055`
- **WHEN** it stores `$07` at `$2000`
- **THEN** aux offset 32768 is `$07`

### Requirement: BCLS fills the 320 by 200 aux plane with zero
JSR `$FFC6` MUST write `$00` to aux offsets 0 through 63999 and RTS. It MUST NOT write main `$2000`, glyph RAM, color RAM, or the palette `$1300`–`$16FF`. It MUST leave RAMWRT and PAGE2 as they were.

#### Scenario: Plane is blank
- **GIVEN** a computer with kernal loaded
- **AND** aux offset 0 is `$FF`
- **AND** aux offset 63999 is `$FF`
- **WHEN** the program JSRs `$FFC6`
- **THEN** aux offset 0 is `$00`
- **AND** aux offset 63999 is `$00`
- **AND** main `$0400` is `$00`

### Requirement: HPLOT uses Apple HGR origin and an 8-bit color
JSR `$FFC9` MUST treat `$12`/`$13` as unsigned X (low, high) and Y as the row. (0,0) MUST be the top-left pixel, X increasing right, Y increasing down. Valid X is 0–319 and valid Y is 0–199. A MUST be stored as the 8-bit palette index at aux `[Y × 320 + X]`. Out of range MUST leave aux unchanged.

#### Scenario: Top-left color
- **GIVEN** a computer with kernal loaded
- **AND** `$12`/`$13` are `$00`/`$00`
- **AND** Y is `$00`
- **AND** A is `$1A`
- **WHEN** the program JSRs `$FFC9`
- **THEN** aux offset 0 is `$1A`

#### Scenario: X 319 Y 199
- **GIVEN** a computer with kernal loaded
- **AND** `$12`/`$13` are `$3F`/`$01`
- **AND** Y is `$C7`
- **AND** A is `$02`
- **WHEN** the program JSRs `$FFC9`
- **THEN** aux offset 63999 is `$02`

#### Scenario: Off-screen is a no-op
- **GIVEN** a computer with kernal loaded
- **AND** `$12`/`$13` are `$40`/`$01`
- **AND** Y is `$00`
- **AND** A is `$03`
- **WHEN** the program JSRs `$FFC9`
- **THEN** aux offset 0 is `$00`

### Requirement: FOVAL fills a clipped oval on aux
JSR `$FF00` MUST fill an axis-aligned oval whose center is `$12`/`$13` (X) and Y (row), horizontal radius `$18`/`$19`, vertical radius `$1A`, and color A. Pixels MUST be palette indexes on the aux plane. Coordinates outside 0–319 and 0–199 MUST be omitted. A zero radius MUST write the center pixel if it is on-screen. Equal radii MUST produce a disk.

#### Scenario: Disk at origin is visible
- **GIVEN** a computer with kernal loaded
- **AND** `$12`/`$13` are `$10 $00`
- **AND** Y is `$10`
- **AND** `$18`/`$19` are `$03 $00`
- **AND** `$1A` is `$03`
- **AND** A is `$0E`
- **WHEN** the program JSRs `$FF00`
- **THEN** aux `[16 × 320 + 16]` is `$0E`

#### Scenario: Off-screen pixels are skipped
- **GIVEN** a computer with kernal loaded
- **AND** `$12`/`$13` are `$00 $00`
- **AND** Y is `$00`
- **AND** `$18`/`$19` are `$05 $00`
- **AND** `$1A` is `$05`
- **AND** A is `$01`
- **WHEN** the program JSRs `$FF00`
- **THEN** aux offset 0 is `$01`
- **AND** no write occurs at a negative X
