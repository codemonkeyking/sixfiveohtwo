# Spec Delta

## MODIFIED Requirements

### Requirement: Kernal lives in high memory below the vectors
Kernal text code MUST occupy `$F800` through `$FFEF`, except the block entries and the routines behind them, which MUST lie within `$E400`–`$E7FF`, the shape entries and the routines behind them, which MUST lie within `$DF8E`–`$E7FF`, and the sprite entries and the routines behind them, which MUST lie within `$E9C2`–`$EDFF`. It MUST NOT write `$FFFA`–`$FFFF`.

#### Scenario: Vector bytes untouched
- **GIVEN** a reset processor
- **AND** memory `$FFFA` is `$AA`
- **WHEN** kernal text is loaded
- **THEN** memory `$FFFA` is `$AA`
- **AND** memory `$FFD2` is a JMP or JSR opcode

#### Scenario: Block entries have a jump table
- **WHEN** the kernal is loaded
- **THEN** `$E400`, `$E403`, `$E406` and `$E409` each hold a JMP opcode

#### Scenario: Shape entries have a jump table
- **WHEN** the kernal is loaded
- **THEN** `$E3F1`, `$E3F4`, `$E3F7`, `$E3FA` and `$E3FD` each hold a JMP opcode

#### Scenario: Sprite entries have a jump table
- **WHEN** the kernal is loaded
- **THEN** `$EDF1`, `$EDF4`, `$EDF7`, `$EDFA` and `$EDFD` each hold a JMP opcode

### Requirement: Shared kernal include documents entries and zero page
The repository MUST ship `include/kernal.asm`. That file MUST comment each kernal jump-table and RDKEY address and MUST define `=` names for those addresses, including `KWAIT` for WAIT at `$FCA8`, and for cursor column `$24`, row `$25`, packed color `$26`, and key latch `$27`. It MUST emit no instruction bytes.

#### Scenario: Include names CLS
- **GIVEN** a reset processor
- **WHEN** a program at `$0A00` uses `.include` of `include/kernal.asm` then `JSR KCLS`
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

#### Scenario: Include names WAIT
- **GIVEN** a reset processor
- **WHEN** a program at `$0A00` uses `.include` of `include/kernal.asm` then `JSR KWAIT`
- **THEN** the assembled JSR operand is `$FCA8`

### Requirement: COUT moves the cursor on Return and Backspace
JSR to `$FDED` with A = `$0D` MUST set the column `$24` to 0 and move to the next row, scrolling the page and staying on row 23 when the row is 23 or more. A = `$08` MUST move back one column, or to column 79 of the row above at column 0, and stay at row 0 column 0. A = `$09` MUST write 1 to 4 spaces via CHROUT, advancing the cursor to the next column that is a multiple of 4; at column 0 it MUST write 4 spaces. None of these three bytes MUST be written as a glyph, and A MUST be kept.

#### Scenario: Return starts the next row
- **GIVEN** the cursor at column 0 row 0
- **WHEN** COUT writes `A`, `B`, `$0D`, `C`
- **THEN** row 0 holds `AB`, row 1 column 0 holds `C`, and the cursor is at column 1 row 1

#### Scenario: Return on the bottom row scrolls
- **GIVEN** the cursor on row 23 after writing `Z`
- **WHEN** COUT writes `$0D`
- **THEN** `Z` is on row 22 and the cursor is at column 0 row 23

#### Scenario: Backspace at column 0
- **GIVEN** the cursor at column 0 row 3
- **WHEN** COUT writes `$08`
- **THEN** the cursor is at column 79 row 2

#### Scenario: Tab at column 0 writes 4 spaces
- **GIVEN** a computer
- **AND** the cursor at column 0 row 0
- **AND** packed color `$26` is `$F0`
- **WHEN** COUT writes `$09`
- **THEN** columns 0–3 of row 0 hold `$20`
- **AND** the cursor is at column 4 row 0
- **AND** A is `$09`

#### Scenario: Tab at column 1 writes 3 spaces
- **GIVEN** a computer
- **AND** the cursor at column 1 row 0
- **WHEN** COUT writes `$09`
- **THEN** columns 1–3 of row 0 hold `$20`
- **AND** the cursor is at column 4 row 0

#### Scenario: Tab at column 3 writes 1 space
- **GIVEN** a computer
- **AND** the cursor at column 3 row 0
- **WHEN** COUT writes `$09`
- **THEN** column 3 of row 0 holds `$20`
- **AND** the cursor is at column 4 row 0

#### Scenario: Tab near end of row wraps
- **GIVEN** a computer
- **AND** the cursor at column 79 row 0
- **WHEN** COUT writes `$09`
- **THEN** column 79 of row 0 holds `$20`
- **AND** the cursor is at column 0 row 1

#### Scenario: Tab does not expand when output is redirected
- **GIVEN** output is redirected to a file
- **WHEN** COUT writes `$09`
- **THEN** the byte `$09` is written to the output file

## ADDED Requirements

### Requirement: Only SETPAL writes the palette
SETPAL MAY write the palette at text bank `$1300`–`$16FF`. Other kernal entry points MUST NOT write the palette.

#### Scenario: Clearing the page keeps the palette
- **WHEN** a program calls CLS
- **THEN** text bank `$1300`–`$16FF` is unchanged

### Requirement: The kernal writes only sprites above the palette
Kernal code MUST NOT write text bank `$1700` or above, except that SPRPUT and SPRPLOT write the sprites at `$2000`–`$2FFF` and SPRTURN writes the turned pictures at `$3000`–`$77FF`.

#### Scenario: Scrolling stays below the sprites
- **WHEN** a program calls SCROLL
- **THEN** text bank `$1700`–`$FFFF` is unchanged

### Requirement: The kernal writes no ROM and no other device
Kernal code MUST NOT write the ROM `$D000`–`$FFFF`, or any address of the I/O page `$0800`–`$09FF` other than the switches, `BANKSEL` and the memory manager.

#### Scenario: A kernal call and the I/O page
- **WHEN** a program calls CLS
- **THEN** every store to `$0800`–`$09FF` is to a switch, `BANKSEL` or the memory manager
- **AND** no store is to `$D000`–`$FFFF`

### Requirement: Shared kernal include names switches and pointers
`include/kernal.asm` MUST define `=` names for video mode `$28`, HPLOT X `$12`/`$13`, RAMWRT/RAMRD/PAGE2 at `$0802`–`$0805` and `$0854`/`$0855` in the I/O page, palette pointer `$0A/$0B`, RND seed `$0C/$0D`, and WRAP text pointer `$0E`/`$0F`.

#### Scenario: Every address has a name
- **WHEN** a reader looks for these addresses in `include/kernal.asm`
- **THEN** each is the value of a `=` name

### Requirement: COUT leaves other bytes to CHROUT
COUT with any byte other than `$0D`, `$08` and `$09` MUST behave as CHROUT. CHROUT at `$FFD2` MUST still write `$0D`, `$08`, and `$09` as glyphs.

#### Scenario: CHROUT writes a tab as a glyph
- **GIVEN** the cursor at column 0 row 0
- **WHEN** CHROUT writes `$09`
- **THEN** column 0 of row 0 holds `$09`
- **AND** the cursor is at column 1 row 0

### Requirement: COUT sends control bytes to a file as they are
When output is redirected, COUT MUST send `$09` to the output file without expansion, as it already does for `$0D` and `$08`.

#### Scenario: Return and Backspace go to the file
- **GIVEN** output is redirected to a file
- **WHEN** COUT writes `$0D` and `$08`
- **THEN** the bytes `$0D` and `$08` are written to the output file
