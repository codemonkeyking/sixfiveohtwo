# kernal-text Specification

## Purpose

Gives 6502 programs C64- and Apple-style text subroutines in high memory so screen writes use JSR instead of host `writeString`.

## Requirements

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
- **THEN** text bank `$0400` is `$41`
- **AND** text bank `$0B80` is `$70`
- **AND** memory `$24` is `$01`

#### Scenario: Write after last row scrolls
- **GIVEN** a computer
- **AND** glyph `$41` at row 1 column 0
- **AND** memory `$24` is `$00`
- **AND** memory `$25` is `$18`
- **AND** memory `$26` is `$70`
- **AND** the accumulator is `$5A`
- **WHEN** the program JSRs `$FFD2` then RTS from `$A000`
- **THEN** text bank `$0400` is `$41`
- **AND** text bank `$0B30` is `$5A`
- **AND** memory `$25` is `$17`

### Requirement: SCROLL moves the page up one row
JSR to `$FFEA` MUST copy glyph rows 1–23 onto 0–22 and the matching color bytes, then fill row 23 with `$20` and packed color `$26`. It MUST NOT write the palette at text bank `$1300`.

#### Scenario: Bottom row becomes the new top
- **GIVEN** a computer
- **AND** glyph `$41` color `$70` at row 1 column 0
- **AND** glyph `$42` color `$12` at row 23 column 0
- **AND** memory `$26` is `$07`
- **WHEN** the program JSRs `$FFEA` then RTS from `$A000`
- **THEN** text bank `$0400` is `$41`
- **AND** text bank `$0B80` is `$70`
- **AND** text bank `$0B30` is `$20`
- **AND** text bank `$12B0` is `$07`

### Requirement: RSCROLL moves the page down one row
JSR to `$FFD5` MUST copy glyph rows 0–22 onto 1–23 and the matching color bytes, then fill row 0 with `$20` and packed color `$26`. It MUST NOT write the palette at text bank `$1300`.

#### Scenario: Top row becomes row 1
- **GIVEN** a computer
- **AND** glyph `$41` color `$70` at row 0 column 0
- **AND** glyph `$42` color `$12` at row 22 column 0
- **AND** memory `$26` is `$07`
- **AND** text bank `$1300` is `$AA`
- **WHEN** the program JSRs `$FFD5` then RTS from `$A000`
- **THEN** text bank `$0450` is `$41`
- **AND** text bank `$0BD0` is `$70`
- **AND** text bank `$0B30` is `$42`
- **AND** text bank `$0400` is `$20`
- **AND** text bank `$0B80` is `$07`
- **AND** text bank `$1300` is `$AA`

### Requirement: CLS blanks the page and homes the cursor
JSR to `$FFE7` MUST fill text bank glyphs `$0400`–`$0B7F` with `$20` and colors `$0B80`–`$12FF` with `$26`, then set `$24` and `$25` to 0. It MUST NOT write the palette at text bank `$1300`.

#### Scenario: Home and last cell are spaces
- **GIVEN** a computer
- **AND** text bank `$0400` is `$41`
- **AND** memory `$26` is `$70`
- **WHEN** the program JSRs `$FFE7` then RTS from `$A000`
- **THEN** text bank `$0400` is `$20`
- **AND** text bank `$0B80` is `$70`
- **AND** memory `$24` is `$00`
- **AND** memory `$25` is `$00`

### Requirement: PLOT sets the write cursor
JSR to `$FFED` MUST store X into `$24` and Y into `$25` when X is 0–79 and Y is 0–23. When X is 80 or more, or Y is 24 or more, it MUST leave `$24` and `$25` unchanged. It MUST NOT write glyph or color RAM.

#### Scenario: Center cell
- **GIVEN** a reset computer
- **AND** memory `$24` is `$00`
- **AND** memory `$25` is `$00`
- **WHEN** the program loads X=`$21` Y=`$0B`, JSRs `$FFED`, then RTS from `$0C00`
- **THEN** memory `$24` is `$21`
- **AND** memory `$25` is `$0B`
- **AND** text bank `$0400` is `$00`

#### Scenario: Out of range leaves the cursor
- **GIVEN** a reset computer
- **AND** memory `$24` is `$05`
- **AND** memory `$25` is `$06`
- **WHEN** the program loads X=`$50` Y=`$0B`, JSRs `$FFED`, then RTS from `$0C00`
- **THEN** memory `$24` is `$05`
- **AND** memory `$25` is `$06`

### Requirement: SETCOL stores packed color
JSR to `$FFD8` MUST store the accumulator in zero page `$26`. It MUST NOT write glyph RAM, color RAM, or palette RAM.

#### Scenario: Packed color is set
- **GIVEN** a computer
- **AND** memory `$26` is `$00`
- **AND** the accumulator is `$70`
- **WHEN** the program JSRs `$FFD8` then RTS from `$0C00`
- **THEN** memory `$26` is `$70`
- **AND** text bank `$0400` is `$00`

### Requirement: GETCOL returns packed color
JSR to `$FFDB` MUST load zero page `$26` into the accumulator. It MUST NOT write `$26`, glyph RAM, color RAM, or palette RAM.

#### Scenario: Packed color is returned
- **GIVEN** a computer
- **AND** memory `$26` is `$12`
- **WHEN** the program JSRs `$FFDB` then RTS from `$0C00`
- **THEN** the accumulator is `$12`
- **AND** memory `$26` is `$12`

### Requirement: SETPAL writes one RGBA slot
JSR to `$FFDE` MUST copy four bytes from the pointer in `$0A`/`$0B` into text bank `$1300 + (X × 4)` when X is 0–255. The pointer MUST be read from main memory, including `$2000`–`$9FFF`. It MUST NOT write text bank `$1700` or main memory.

#### Scenario: Slot 1 is replaced
- **GIVEN** a computer
- **AND** memory `$0A` is `$00`
- **AND** memory `$0B` is `$30`
- **AND** main memory `$3000` through `$3003` is `$11 $22 $33 $44`
- **AND** X is `$01`
- **WHEN** the program JSRs `$FFDE` then RTS from `$A010`
- **THEN** text bank `$1304` is `$11`
- **AND** text bank `$1305` is `$22`
- **AND** text bank `$1306` is `$33`
- **AND** text bank `$1307` is `$44`
- **AND** memory `$1700` is `$00`

#### Scenario: Slot 255 is replaced
- **GIVEN** a computer
- **AND** memory `$0A` is `$00`
- **AND** memory `$0B` is `$30`
- **AND** main memory `$3000` through `$3003` is `$51 $52 $53 $54`
- **AND** X is `$FF`
- **WHEN** the program JSRs `$FFDE` then RTS from `$A010`
- **THEN** text bank `$16FC` is `$51`
- **AND** text bank `$16FF` is `$54`

### Requirement: GETPAL reads one RGBA slot
JSR to `$FFE1` MUST copy four bytes from text bank `$1300 + (X × 4)` to the pointer in `$0A`/`$0B` in main memory, including `$2000`–`$9FFF`, when X is 0–255.

#### Scenario: Slot 0 is copied out
- **GIVEN** a computer
- **AND** text bank `$1300` through `$1303` is `$01 $02 $03 $04`
- **AND** memory `$0A` is `$10`
- **AND** memory `$0B` is `$30`
- **AND** X is `$00`
- **WHEN** the program JSRs `$FFE1` then RTS from `$A020`
- **THEN** main memory `$3010` is `$01`
- **AND** main memory `$3011` is `$02`
- **AND** main memory `$3012` is `$03`
- **AND** main memory `$3013` is `$04`

### Requirement: RND returns the next seed byte
JSR to `$FFE4` MUST update the 16-bit seed in `$0C` (low) and `$0D` (high) and leave a new 8-bit value in A. The same seed MUST yield the same A. It MUST NOT write glyph RAM, color RAM, or palette RAM.

#### Scenario: Known seed is deterministic
- **GIVEN** a computer
- **AND** memory `$0C` is `$01`
- **AND** memory `$0D` is `$00`
- **WHEN** the program JSRs `$FFE4` then RTS from `$0C00`
- **THEN** the accumulator equals the value produced from that seed
- **AND** memory `$0C`/`$0D` is not `$01`/`$00`
- **AND** text bank `$0400` is `$00`

### Requirement: WRAP prints a NUL-terminated block from a pointer
WRAP at `$FFCF` MUST read a NUL-terminated string from the 16-bit pointer at `$0E`/`$0F`. X MUST be the start column and Y the start row. A MUST be the last column that may hold a glyph; `$00` MUST mean column 79. Glyphs MUST use packed color `$26`. WRAP MUST RTS.

#### Scenario: Short line at origin
- **GIVEN** a computer with kernal loaded
- **AND** memory at `$2000` is `Hi` then `$00`
- **AND** `$0E`/`$0F` point at `$2000`
- **WHEN** WRAP is JSRed with X=`$00`, Y=`$00`, A=`$00`
- **THEN** text bank `$0400` is `$48`
- **AND** text bank `$0401` is `$69`

### Requirement: WRAP breaks on spaces at the last column
When the next word would pass the last column, WRAP MUST start a new row at the original start column and MUST NOT print the space that caused the wrap.

#### Scenario: Wrap at last space
- **GIVEN** a computer with kernal loaded
- **AND** the string `aa bb` then `$00` at `$2000`
- **AND** `$0E`/`$0F` point at `$2000`
- **WHEN** WRAP is JSRed with X=`$00`, Y=`$00`, A=`$04`
- **THEN** row 0 columns 0–1 are `aa`
- **AND** row 1 columns 0–1 are `bb`
- **AND** column 2 of row 0 is not `b`

### Requirement: WRAP treats `$0A` as a newline to the start column
A `$0A` byte MUST not be written as a glyph. WRAP MUST move to the next row at the original start column.

#### Scenario: Newline at margin
- **GIVEN** a computer with kernal loaded
- **AND** the string `A` then `$0A` then `B` then `$00` at `$2000`
- **AND** `$0E`/`$0F` point at `$2000`
- **WHEN** WRAP is JSRed with X=`$05`, Y=`$01`, A=`$4F`
- **THEN** glyph at row 1 column 5 is `$41`
- **AND** glyph at row 2 column 5 is `$42`
- **AND** no `$0A` glyph is stored

### Requirement: WRAP splits a word that is longer than the line
If a word has no space before the last column, WRAP MUST write up to that column, then continue the word on the next row at the start column.

#### Scenario: Overlong word
- **GIVEN** a computer with kernal loaded
- **AND** the string `abcd` then `$00` at `$2000`
- **AND** `$0E`/`$0F` point at `$2000`
- **WHEN** WRAP is JSRed with X=`$00`, Y=`$00`, A=`$01`
- **THEN** row 0 columns 0–1 are `ab`
- **AND** row 1 columns 0–1 are `cd`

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

### Requirement: Include names divide, square-root, and FOVAL
`include/kernal.asm` MUST define `KUDIV` as `$FFB6`, `KSDIV` as `$FFB9`, `KUSQRT` as `$FFBC`, and `KFOVAL` as `$FF00`, plus oval radii `$18`/`$19` and `$1A`. It MUST still emit no instruction bytes.

#### Scenario: Include names UDIV
- **GIVEN** a reset processor
- **WHEN** a program at `$0C00` uses `.include` of `include/kernal.asm` then `JSR KUDIV`
- **THEN** the assembled JSR operand is `$FFB6`

#### Scenario: Include names FOVAL
- **GIVEN** a reset processor
- **WHEN** a program at `$0C00` uses `.include` of `include/kernal.asm` then `JSR KFOVAL`
- **THEN** the assembled JSR operand is `$FF00`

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

### Requirement: Include names the shape entries
`include/kernal.asm` MUST define `KOVAL` `$E3F1`, `KRECT` `$E3F4`, `KFRECT` `$E3F7`, `KPOLY` `$E3FA` and `KFPOLY` `$E3FD`, and names for the polygon table and work-area pointers, each with a comment. It MUST still emit no bytes.

#### Scenario: Include names FPOLY
- **WHEN** a program uses `.include` of `include/kernal.asm` then `JSR KFPOLY`
- **THEN** the assembled JSR operand is `$E3FD`

### Requirement: Include names the sprite entries
`include/kernal.asm` MUST define `KSPRPUT` `$EDF7`, `KSPRPLOT` `$EDFA`, `KSPRDRAW` `$EDFD`, `TXSPRITE` `$2000` for the sprites' offset in bank 1, `SPRFLIPH` `$01` and `SPRFLIPV` `$02` for the flip bits, and `MMPAL` `$0866` and `MMRECTP` `$09` for the packed copy, each with a comment. It MUST still emit no bytes.

#### Scenario: Include names SPRDRAW
- **WHEN** a program uses `.include` of `include/kernal.asm` then `JSR KSPRDRAW`
- **THEN** the assembled JSR operand is `$EDFD`

### Requirement: Include names the turning entries
`include/kernal.asm` MUST define `KSPRTURN` `$EDF4`, `KTRNDRAW` `$EDF1`, and `TXTURNED` `$3000` for the turned pictures' offset in bank 1, each with a comment. It MUST still emit no bytes.

#### Scenario: Include names SPRTURN
- **WHEN** a program uses `.include` of `include/kernal.asm` then `JSR KSPRTURN`
- **THEN** the assembled JSR operand is `$EDF4`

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
