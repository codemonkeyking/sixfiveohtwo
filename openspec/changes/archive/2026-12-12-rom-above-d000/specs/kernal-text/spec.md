## MODIFIED Requirements

### Requirement: CHROUT writes a glyph and packed color
JSR to `$FFD2` MUST store accumulator as the glyph at the cursor cell, store the packed color from zero page `$26` into color RAM at the same index, then advance the cursor by one column and wrap at column 80. Cursor column is `$24` and row is `$25`. When `$25` is 24 at entry, CHROUT MUST scroll, set `$25` to 23, then write.

#### Scenario: Home glyph via CHROUT
- **GIVEN** a reset processor
- **AND** kernal text is loaded
- **AND** memory `$24` is `$00`
- **AND** memory `$25` is `$00`
- **AND** memory `$26` is `$70`
- **AND** the accumulator is `$41`
- **WHEN** the program JSRs `$FFD2` then RTS from `$A000`
- **THEN** memory `$0400` is `$41`
- **AND** memory `$0B80` is `$70`
- **AND** memory `$24` is `$01`

#### Scenario: Write after last row scrolls
- **GIVEN** a computer
- **AND** glyph `$41` at row 1 column 0
- **AND** memory `$24` is `$00`
- **AND** memory `$25` is `$18`
- **AND** memory `$26` is `$70`
- **AND** the accumulator is `$5A`
- **WHEN** the program JSRs `$FFD2` then RTS from `$A000`
- **THEN** memory `$0400` is `$41`
- **AND** memory `$0B30` is `$5A`
- **AND** memory `$25` is `$17`

### Requirement: SCROLL moves the page up one row
JSR to `$FFEA` MUST copy glyph rows 1–23 onto 0–22 and the matching color bytes, then fill row 23 with `$20` and packed color `$26`. It MUST NOT write the palette at `$1300`.

#### Scenario: Bottom row becomes the new top
- **GIVEN** a computer
- **AND** glyph `$41` color `$70` at row 1 column 0
- **AND** glyph `$42` color `$12` at row 23 column 0
- **AND** memory `$26` is `$07`
- **WHEN** the program JSRs `$FFEA` then RTS from `$A000`
- **THEN** memory `$0400` is `$41`
- **AND** memory `$0B80` is `$70`
- **AND** memory `$0B30` is `$20`
- **AND** memory `$12B0` is `$07`

### Requirement: RSCROLL moves the page down one row
JSR to `$FFD5` MUST copy glyph rows 0–22 onto 1–23 and the matching color bytes, then fill row 0 with `$20` and packed color `$26`. It MUST NOT write the palette at `$1300`.

#### Scenario: Top row becomes row 1
- **GIVEN** a computer
- **AND** glyph `$41` color `$70` at row 0 column 0
- **AND** glyph `$42` color `$12` at row 22 column 0
- **AND** memory `$26` is `$07`
- **AND** memory `$1300` is `$AA`
- **WHEN** the program JSRs `$FFD5` then RTS from `$A000`
- **THEN** memory `$0450` is `$41`
- **AND** memory `$0BD0` is `$70`
- **AND** memory `$0B30` is `$42`
- **AND** memory `$0400` is `$20`
- **AND** memory `$0B80` is `$07`
- **AND** memory `$1300` is `$AA`

### Requirement: CLS blanks the page and homes the cursor
JSR to `$FFE7` MUST fill glyphs `$0400`–`$0B7F` with `$20` and color RAM `$0B80`–`$12FF` with `$26`, then set `$24` and `$25` to 0. It MUST NOT write the palette at `$1300`.

#### Scenario: Home and last cell are spaces
- **GIVEN** a computer
- **AND** memory `$0400` is `$41`
- **AND** memory `$26` is `$70`
- **WHEN** the program JSRs `$FFE7` then RTS from `$A000`
- **THEN** memory `$0400` is `$20`
- **AND** memory `$0B80` is `$70`
- **AND** memory `$24` is `$00`
- **AND** memory `$25` is `$00`

### Requirement: SETPAL writes one RGBA slot
JSR to `$FFDE` MUST copy four bytes from the pointer in `$0A`/`$0B` into `$1300 + (X × 4)` when X is 0–255. It MUST NOT write `$1700`.

#### Scenario: Slot 1 is replaced
- **GIVEN** a computer
- **AND** memory `$0A` is `$00`
- **AND** memory `$0B` is `$A0`
- **AND** memory `$A000` through `$A003` is `$11 $22 $33 $44`
- **AND** X is `$01`
- **WHEN** the program JSRs `$FFDE` then RTS from `$A010`
- **THEN** memory `$1304` is `$11`
- **AND** memory `$1305` is `$22`
- **AND** memory `$1306` is `$33`
- **AND** memory `$1307` is `$44`
- **AND** memory `$1700` is `$00`

#### Scenario: Slot 255 is replaced
- **GIVEN** a computer
- **AND** memory `$0A` is `$00`
- **AND** memory `$0B` is `$A0`
- **AND** memory `$A000` through `$A003` is `$51 $52 $53 $54`
- **AND** X is `$FF`
- **WHEN** the program JSRs `$FFDE` then RTS from `$A010`
- **THEN** memory `$16FC` is `$51`
- **AND** memory `$16FF` is `$54`

### Requirement: GETPAL reads one RGBA slot
JSR to `$FFE1` MUST copy four bytes from `$1300 + (X × 4)` to the pointer in `$0A`/`$0B` when X is 0–255.

#### Scenario: Slot 0 is copied out
- **GIVEN** a computer
- **AND** memory `$1300` through `$1303` is `$01 $02 $03 $04`
- **AND** memory `$0A` is `$10`
- **AND** memory `$0B` is `$A0`
- **AND** X is `$00`
- **WHEN** the program JSRs `$FFE1` then RTS from `$A020`
- **THEN** memory `$A010` is `$01`
- **AND** memory `$A011` is `$02`
- **AND** memory `$A012` is `$03`
- **AND** memory `$A013` is `$04`

### Requirement: Kernal lives in high memory below the vectors
Kernal text code MUST occupy `$F800` through `$FFEF`. It MUST NOT write `$FFFA`–`$FFFF`. SETPAL MAY write the palette `$1300`–`$16FF`. Other kernal entry points MUST NOT write the palette. Kernal code MUST NOT write `$1700` or any address in the ROM `$D000`–`$FFFF`.

#### Scenario: Vector bytes untouched
- **GIVEN** a reset processor
- **AND** memory `$FFFA` is `$AA`
- **WHEN** kernal text is loaded
- **THEN** memory `$FFFA` is `$AA`
- **AND** memory `$FFD2` is a JMP or JSR opcode

### Requirement: Shared kernal include documents entries and zero page
The repository MUST ship `include/kernal.asm`. That file MUST comment each kernal jump-table and RDKEY address and MUST define `=` names for those addresses and for cursor column `$24`, row `$25`, packed color `$26`, key latch `$27`, video mode `$28`, HPLOT X `$12`/`$13`, RAMWRT/RAMRD/PAGE2 at `$D002`–`$D005` and `$D054`/`$D055` in the I/O page, palette pointer `$0A/$0B`, RND seed `$0C/$0D`, and WRAP text pointer `$0E`/`$0F`. It MUST emit no instruction bytes.

#### Scenario: Include names CLS
- **GIVEN** a reset processor
- **WHEN** a program at `$A000` uses `.include` of `include/kernal.asm` then `JSR KCLS`
- **THEN** the assembled JSR operand is `$FFE7`

#### Scenario: Include names packed color
- **GIVEN** a reset processor
- **WHEN** a program uses `.include` of `include/kernal.asm` then `LDA PACKCOL`
- **THEN** the assembled operand is `$26`

#### Scenario: Include names WRAP
- **GIVEN** a reset processor
- **WHEN** a program at `$A000` uses `.include` of `include/kernal.asm` then `JSR KWRAP`
- **THEN** the assembled JSR operand is `$FFCF`

#### Scenario: Include names GRAPH
- **GIVEN** a reset processor
- **WHEN** a program at `$A000` uses `.include` of `include/kernal.asm` then `JSR KGRAPH`
- **THEN** the assembled JSR operand is `$FFC3`
