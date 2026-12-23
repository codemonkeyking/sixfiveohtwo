# Spec Delta

## ADDED Requirements

### Requirement: PRINT writes a NUL-terminated string
JSR `$E400` (PRINT) MUST write the string at the main address in `$0E`/`$0F`, up to its NUL, at the cursor in color `$26`. The page, the cursor and the scrolling MUST end up as if each byte had gone through COUT, except that `$0A` MUST act as Return. The string MAY be longer than 256 bytes. PRINT MUST leave `$0E`/`$0F` at the NUL.

#### Scenario: Same result as COUT
- **GIVEN** strings of glyphs, `$0D`, `$08` and `$09` of up to 3,000 bytes, and cursors anywhere on the page
- **WHEN** one computer prints each with PRINT and another with a COUT loop
- **THEN** both text pages and both cursors are equal

#### Scenario: Line feed starts a new line
- **GIVEN** the cursor at column 0 row 0
- **WHEN** PRINT writes `A`, `$0A`, `B`
- **THEN** row 0 holds `A`, row 1 holds `B`, and no `$0A` glyph is stored

### Requirement: PRINTN writes a counted buffer
JSR `$E403` (PRINTN) MUST write the `$14`/`$15` bytes at the main address in `$0E`/`$0F` as PRINT does, but MUST NOT stop at `$00`, which it MUST write as COUT does. A length of 0 MUST write nothing.

#### Scenario: Buffer without a terminator
- **GIVEN** main `$3000` holds `HELLO!` and the length is 5
- **WHEN** a program JSRs `$E403`
- **THEN** the row holds `HELLO` and the cursor is at column 5

### Requirement: Block printing follows redirection
While output is redirected, PRINT and PRINTN MUST send each byte to the output file in order, and MUST NOT change the page or the cursor.

#### Scenario: Print to a file
- **GIVEN** output is redirected to a file
- **WHEN** PRINT writes `one`, `$0D`, `two`
- **THEN** the file holds `one`, a line feed and `two`
- **AND** the text page is unchanged

### Requirement: Printing stays within cycle limits
When nothing scrolls, CHROUT MUST take at most 150 cycles from its first instruction through its RTS. A 74-character line with no control characters, starting at column 0, MUST take at most 2,000 cycles through PRINT and at most 9,700 through WRAP.

#### Scenario: Measure a line
- **GIVEN** a 74-character line of 15 words and the cursor at column 0 row 0
- **WHEN** a test counts the cycles of CHROUT, PRINT and WRAP
- **THEN** each is within its limit

### Requirement: CHROUT keeps X and Y
CHROUT MUST return with X and Y as they were at entry.

#### Scenario: Registers survive
- **GIVEN** X is `$12` and Y is `$34`
- **WHEN** a program JSRs `$FFD2`, with and without a scroll
- **THEN** X is `$12` and Y is `$34`

### Requirement: Include names the block entries
`include/kernal.asm` MUST define `KPRINT` `$E400`, `KPRINTN` `$E403`, `KMCOPY` `$E406` and `KMFILL` `$E409`, the rectangle registers, and the memory-manager commands `$05`–`$08`, each with a comment. It MUST still emit no bytes.

#### Scenario: Include names PRINT
- **WHEN** a program uses `.include` of `include/kernal.asm` then `JSR KPRINT`
- **THEN** the assembled JSR operand is `$E400`

## MODIFIED Requirements

### Requirement: Kernal lives in high memory below the vectors
Kernal text code MUST occupy `$F800` through `$FFEF`, except the block entries and the routines behind them, which MUST lie within `$E400`–`$E7FF`. It MUST NOT write `$FFFA`–`$FFFF`. SETPAL MAY write the palette at text bank `$1300`–`$16FF`. Other kernal entry points MUST NOT write the palette. Kernal code MUST NOT write text bank `$1700` or above, and MUST NOT write any address in the ROM `$D000`–`$FFFF` other than the I/O-page switches and `BANKSEL`.

#### Scenario: Vector bytes untouched
- **GIVEN** a reset processor
- **AND** memory `$FFFA` is `$AA`
- **WHEN** kernal text is loaded
- **THEN** memory `$FFFA` is `$AA`
- **AND** memory `$FFD2` is a JMP or JSR opcode

#### Scenario: Block entries have a jump table
- **WHEN** the kernal is loaded
- **THEN** `$E400`, `$E403`, `$E406` and `$E409` each hold a JMP opcode
