# Spec Delta

## ADDED Requirements

### Requirement: WRAP prints a NUL-terminated block from a pointer
WRAP at `$FFCF` MUST read a NUL-terminated string from the 16-bit pointer at `$0E`/`$0F`. X MUST be the start column and Y the start row. A MUST be the last column that may hold a glyph; `$00` MUST mean column 79. Glyphs MUST use packed color `$26`. WRAP MUST RTS.

#### Scenario: Short line at origin
- **GIVEN** a computer with kernal loaded
- **AND** memory at `$2000` is `Hi` then `$00`
- **AND** `$0E`/`$0F` point at `$2000`
- **WHEN** WRAP is JSRed with X=`$00`, Y=`$00`, A=`$00`
- **THEN** glyph `$0400` is `$48`
- **AND** glyph `$0401` is `$69`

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

## MODIFIED Requirements

### Requirement: Shared kernal include documents entries and zero page
The repository MUST ship `include/kernal.asm`. That file MUST comment each kernal jump-table and RDKEY address and MUST define `=` names for those addresses and for cursor column `$24`, row `$25`, packed color `$26`, key latch `$27`, palette pointer `$0A/$0B`, RND seed `$0C/$0D`, and WRAP text pointer `$0E`/`$0F`. It MUST emit no instruction bytes.

#### Scenario: Include names CLS
- **GIVEN** a reset processor
- **WHEN** a program at `$0C00` uses `.include` of `include/kernal.asm` then `JSR KCLS`
- **THEN** the assembled JSR operand is `$FFE7`

#### Scenario: Include names packed color
- **GIVEN** a reset processor
- **WHEN** a program uses `.include` of `include/kernal.asm` then `LDA PACKCOL`
- **THEN** the assembled operand is `$26`

#### Scenario: Include names WRAP
- **GIVEN** a reset processor
- **WHEN** a program at `$0C00` uses `.include` of `include/kernal.asm` then `JSR KWRAP`
- **THEN** the assembled JSR operand is `$FFCF`
