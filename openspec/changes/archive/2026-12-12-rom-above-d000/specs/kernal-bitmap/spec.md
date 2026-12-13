## MODIFIED Requirements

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
