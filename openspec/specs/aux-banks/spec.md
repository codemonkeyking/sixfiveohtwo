# aux-banks Specification

## Purpose

Three 64KiB aux banks beside main memory: bank 1 for text glyphs, colors, the palette, the hires font and the OS shell's stage list, and banks 2 and 3 for two hires pages, reached through the BANKSEL window and kept out of the way of programs that load at $0A00.

## Requirements

### Requirement: Three aux banks hold video memory
A created computer MUST have three 64KiB aux banks besides main memory. Bank 1, the text bank, MUST hold the glyphs at `$0400`–`$0B7F`, the colors at `$0B80`–`$12FF`, the palette at `$1300`–`$16FF`, 32 sprites at `$2000`–`$2FFF`, and 64 turned pictures at `$3000`–`$77FF`.

#### Scenario: The default palette is in the text bank
- **WHEN** a computer is created
- **THEN** text bank `$1300`–`$16FF` holds the default palette
- **AND** main memory `$1300`–`$16FF` is `$00`

#### Scenario: Sprites start empty
- **WHEN** a computer is created
- **THEN** text bank `$2000`–`$2FFF` is all `$00`

#### Scenario: Turned pictures start empty
- **WHEN** a computer is created
- **THEN** text bank `$3000`–`$77FF` is all `$00`

### Requirement: BANKSEL picks the window bank and half
`BANKSEL` at `$D070` MUST choose what the `$2000`–`$9FFF` window reaches while RAMRD or RAMWRT is on. Bits 1–0 MUST name the bank (1, 2, or 3) and bit 2 MUST pick the half: clear for offsets 0–32767, set for 32768–65535. Window address `$2000 + n` MUST reach offset `n` of the low half or `32768 + n` of the high half. A value whose bank bits are 0 MUST leave the window on main. After create, `BANKSEL` MUST be `$02`.

#### Scenario: Text bank through the window
- **GIVEN** a computer
- **WHEN** a program stores `$01` at `$D070`, stores to `$D005`, and stores `$41` at `$2400`
- **THEN** text bank `$0400` is `$41`
- **AND** main `$2400` is unchanged

#### Scenario: High half of hires page 2
- **GIVEN** a computer
- **WHEN** a program stores `$07` at `$D070`, stores to `$D005`, and stores `$55` at `$2000`
- **THEN** bank 3 offset 32768 is `$55`

#### Scenario: BANKSEL reads back
- **GIVEN** a computer
- **WHEN** a program stores `$06` at `$D070` and loads `$D070`
- **THEN** the accumulator is `$06`

### Requirement: PAGE2 picks the shown hires page
With PAGE2 off, bitmap mode MUST show bank 2; with PAGE2 on, it MUST show bank 3. PAGE2 MUST NOT change what the window reaches, so a program can draw one page while the other is shown.

#### Scenario: Draw the back page, then flip
- **GIVEN** a computer in bitmap mode with PAGE2 off
- **WHEN** a program sets `BANKSEL` to `$03`, plots a pixel with HPLOT, and then stores to `$D055`
- **THEN** the pixel was not shown before the store to `$D055`
- **AND** it is shown after

### Requirement: Kernal text routines leave the window alone
Kernal text entry points (CHROUT, COUT, SCROLL, RSCROLL, CLS, PLOT, SETCOL, GETCOL, SETPAL, GETPAL, WRAP, RDKEY) MUST return with RAMRD, RAMWRT, and `BANKSEL` as they were at entry, reaching the text bank through the memory manager. Data they read from or write to a caller's pointer MUST be main memory.

#### Scenario: CHROUT keeps a program's bank
- **GIVEN** a computer with `BANKSEL` `$03` and RAMWRT on
- **WHEN** a program JSRs CHROUT with A `$41`
- **THEN** the glyph lands in the text bank
- **AND** `BANKSEL` is still `$03` and RAMWRT is still on

### Requirement: Programs may run from main $2000–$9FFF
Main memory `$2000`–`$9FFF` MUST behave as ordinary RAM for code and data while RAMRD and RAMWRT are off. Programs MAY load anywhere from `$0A00` to `$CFFF`. A program that turns RAMRD on itself MUST NOT be running from, or reading its own data in, `$2000`–`$9FFF` while it is on.

#### Scenario: Code in the window range calls the kernal
- **GIVEN** a program at `$3000` that JSRs CHROUT with A `$41` and then RTS
- **WHEN** it runs
- **THEN** it returns normally
- **AND** text bank `$0400` is `$41`

### Requirement: OS buffers and programs move down
The OS I/O buffer MUST be at `$0400`, the current directory text at `$0500`, and the command line copy at `$0600`; `$0700`–`$07FF` MUST be reserved for the OS and vi's path; `$0800`–`$09FF` MUST be the I/O page. The default program origin MUST be `$0A00`, and every example and `/bin` program MUST load at `$0A00`. Programs MAY load anywhere from `$0A00` to `$CFFF`.

#### Scenario: Examples load at $0A00
- **WHEN** a reader opens any `.asm` file in `examples/` or `examples/bin/`
- **THEN** its origin is `$0A00`

### Requirement: The kernal include names the banks
`include/kernal.asm` MUST define `BANKSEL` `$D070`, the memory manager registers (`MMMAIN`, `MMOFF`, `MMBANK`, `MMLEN`, `MMCMD`, `MMFILL`, `MMDST`, `MMDBANK`) and commands (`MMSTASH`, `MMFETCH`, `MMFILLC`, `MMMOVE`, `MMCOPY`), the kernal entry `KBCOPY` `$FFF0`, and the text bank offsets `TXGLYPH` `$0400`, `TXCOLOR` `$0B80`, and `TXPAL` `$1300`.

#### Scenario: Include names the bank register
- **GIVEN** a reset processor
- **WHEN** a program uses `.include` of `include/kernal.asm` then `STA BANKSEL`
- **THEN** the assembled operand is `$D070`

#### Scenario: Include names the copy entry
- **GIVEN** a reset processor
- **WHEN** a program uses `.include` of `include/kernal.asm` then `JSR KBCOPY`
- **THEN** the assembled operand is `$FFF0`

### Requirement: The OS shell has parts of the text bank
In bank 1, `$0000`–`$03FF`, `$1700`–`$1FFF`, `$F000`–`$F502`, `$F600`–`$F7FF` and `$FC00`–`$FFFF` MUST belong to the OS shell. No other part of bank 1 besides these and the video memory is reserved for unimplemented features.

#### Scenario: The map names the parts of the shell
- **WHEN** a reader looks at bank 1 in the memory map
- **THEN** these five ranges are named for the OS shell

### Requirement: Aux banks 2 and 3 hold the hires pages
Bank 2 MUST hold hires page 1 and bank 3 MUST hold hires page 2, each a 320×200 picture at offsets 0–63999.

#### Scenario: The last pixel of page 1
- **WHEN** a program writes offset 63999 of bank 2
- **THEN** the pixel at column 319, row 199 of hires page 1 has that color
- **AND** bank 3 is unchanged
