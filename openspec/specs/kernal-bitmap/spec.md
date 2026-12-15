# kernal-bitmap Specification

## Purpose

Gives 6502 programs an Apple IIe–style aux bank for 320×200 8 bpp (256 palette indexes) and kernal calls to show, clear, and plot that plane with HGR origin at the top-left.

## Requirements

### Requirement: GRAPH selects bitmap and TEXT selects text
JSR `$FFC3` MUST store `$01` at `$28` and RTS. JSR `$FFC0` MUST store `$00` at `$28` and RTS. After computer create, `$28` MUST be `$00`. Neither call MUST write a hires bank or the text bank.

#### Scenario: GRAPH then TEXT
- **GIVEN** a computer with kernal loaded
- **WHEN** the program JSRs `$FFC3` then `$FFC0`
- **THEN** memory `$28` is `$00`

### Requirement: Soft switches select aux writes and reads in the bitmap window
A write to `$D005` MUST send later stores in `$2000`–`$9FFF` to the bank and half `BANKSEL` names. A write to `$D004` MUST send them to main. A write to `$D003` MUST read that window from the selected bank; `$D002` MUST read main. After create, both MUST be off. ZP `$0000`–`$01FF` MUST stay on main.

#### Scenario: RAMWRT hits aux not main
- **GIVEN** a computer with kernal loaded
- **AND** the program has written `$D005`
- **WHEN** it stores `$AA` at `$2000`
- **THEN** bank 2 offset 0 is `$AA`
- **AND** main `$2000` is unchanged

#### Scenario: RAMWRT off leaves main
- **GIVEN** a computer with kernal loaded
- **WHEN** it stores `$BB` at `$2000`
- **THEN** main `$2000` is `$BB`

### Requirement: BCLS fills the 320 by 200 aux plane with zero
JSR `$FFC6` MUST write `$00` to offsets 0 through 63999 of the hires bank `BANKSEL` names (bank 2 or 3) and RTS. It MUST NOT write main `$2000`, the other hires bank, or the text bank. It MUST leave RAMRD, RAMWRT, PAGE2, and `BANKSEL` as they were.

#### Scenario: Plane is blank
- **GIVEN** a computer with kernal loaded
- **AND** bank 2 offsets 0 and 63999 are `$FF`
- **AND** bank 3 offset 0 is `$FF`
- **WHEN** the program JSRs `$FFC6`
- **THEN** bank 2 offsets 0 and 63999 are `$00`
- **AND** bank 3 offset 0 is `$FF`
- **AND** text bank `$0400` is unchanged

#### Scenario: Clear the back page
- **GIVEN** a computer with kernal loaded
- **AND** `BANKSEL` is `$03`
- **AND** bank 3 offset 0 is `$FF`
- **WHEN** the program JSRs `$FFC6`
- **THEN** bank 3 offset 0 is `$00`

### Requirement: HPLOT uses Apple HGR origin and an 8-bit color
JSR `$FFC9` MUST treat `$12`/`$13` as unsigned X (low, high) and Y as the row. (0,0) MUST be the top-left pixel, X increasing right, Y increasing down. Valid X is 0–319 and valid Y is 0–199. A MUST be stored as the 8-bit palette index at offset `[Y × 320 + X]` of the hires bank `BANKSEL` names. Out of range MUST leave the bank unchanged. HPLOT MUST leave RAMRD, RAMWRT, and `BANKSEL` as they were.

#### Scenario: Top-left color
- **GIVEN** a computer with kernal loaded
- **AND** `$12`/`$13` are `$00`/`$00`
- **AND** Y is `$00`
- **AND** A is `$1A`
- **WHEN** the program JSRs `$FFC9`
- **THEN** bank 2 offset 0 is `$1A`

#### Scenario: X 319 Y 199
- **GIVEN** a computer with kernal loaded
- **AND** `$12`/`$13` are `$3F`/`$01`
- **AND** Y is `$C7`
- **AND** A is `$02`
- **WHEN** the program JSRs `$FFC9`
- **THEN** bank 2 offset 63999 is `$02`

#### Scenario: Off-screen is a no-op
- **GIVEN** a computer with kernal loaded
- **AND** `$12`/`$13` are `$40`/`$01`
- **AND** Y is `$00`
- **AND** A is `$03`
- **WHEN** the program JSRs `$FFC9`
- **THEN** bank 2 offset 0 is `$00`

#### Scenario: Plot on page 2
- **GIVEN** a computer with kernal loaded
- **AND** `BANKSEL` is `$03`
- **AND** `$12`/`$13` are `$00`/`$00`, Y is `$00`, and A is `$09`
- **WHEN** the program JSRs `$FFC9`
- **THEN** bank 3 offset 0 is `$09`
- **AND** bank 2 offset 0 is `$00`

### Requirement: FOVAL fills a clipped oval on aux
JSR `$FF00` MUST fill an axis-aligned oval whose center is `$12`/`$13` (X) and Y (row), horizontal radius `$18`/`$19`, vertical radius `$1A`, and color A. Pixels MUST be palette indexes in the hires bank `BANKSEL` names. Coordinates outside 0–319 and 0–199 MUST be omitted. A zero radius MUST write the center pixel if it is on-screen. Equal radii MUST produce a disk.

#### Scenario: Disk at origin is visible
- **GIVEN** a computer with kernal loaded
- **AND** `$12`/`$13` are `$10 $00`
- **AND** Y is `$10`
- **AND** `$18`/`$19` are `$03 $00`
- **AND** `$1A` is `$03`
- **AND** A is `$0E`
- **WHEN** the program JSRs `$FF00`
- **THEN** bank 2 `[16 × 320 + 16]` is `$0E`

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

### Requirement: BCOPY copies the drawing page over the other hires page
JSR `$FFF0` MUST copy offsets 0 through 63999 of the hires bank `BANKSEL` names (bank 2 or 3) onto the other hires bank and RTS, so with `BANKSEL` 3 hires page 2 lands on page 1. It MUST leave the source bank, main memory, and the text bank unchanged. It MUST leave RAMRD, RAMWRT, PAGE2, and `BANKSEL` as they were, and MUST add only its own instructions to the cycle total. When `BANKSEL` does not name bank 2 or 3 it MUST change nothing.

#### Scenario: Page 2 lands on page 1
- **GIVEN** a computer with kernal loaded
- **AND** `BANKSEL` is `$03`
- **AND** bank 3 offsets 0 and 63999 are `$11` and `$22`
- **AND** bank 2 offset 0 is `$FF`
- **WHEN** the program JSRs `$FFF0`
- **THEN** bank 2 offsets 0 and 63999 are `$11` and `$22`
- **AND** bank 3 offsets 0 and 63999 are still `$11` and `$22`

#### Scenario: Page 1 can be saved to page 2
- **GIVEN** a computer with kernal loaded
- **AND** `BANKSEL` is `$02`
- **AND** bank 2 offset 100 is `$33`
- **WHEN** the program JSRs `$FFF0`
- **THEN** bank 3 offset 100 is `$33`

#### Scenario: Other memory and switches are untouched
- **GIVEN** a computer with kernal loaded and `BANKSEL` `$03`
- **WHEN** the program JSRs `$FFF0`
- **THEN** text bank `$0400` is unchanged
- **AND** `BANKSEL` is still `$03`
- **AND** the cycle total grew by under 100

#### Scenario: A text bank selection does nothing
- **GIVEN** `BANKSEL` is `$01` and bank 2 offset 0 is `$FF`
- **WHEN** the program JSRs `$FFF0`
- **THEN** bank 2 offset 0 is still `$FF`

### Requirement: LINE draws a line on the hires bank
JSR `$FFF6` (LINE) MUST draw a straight line in the color index in A from (X0, Y0) to (X1, Y1) on the hires bank `BANKSEL` names, with X0 in `$12`/`$13`, Y0 in the Y register, X1 in `$14`/`$15`, and Y1 in `$16`. It MUST write both end pixels and, for any slope, exactly `max(|dx|, |dy|) + 1` pixels, one per step along the longer axis. A line with an end outside X 0-319 or Y 0-199 MUST draw nothing. LINE MUST NOT write the other hires bank or the text bank.

#### Scenario: Horizontal line
- **WHEN** a program calls LINE from (10, 5) to (19, 5) with color 7
- **THEN** exactly the ten pixels (10..19, 5) are 7

#### Scenario: Reverse direction draws the same pixels
- **WHEN** a program calls LINE from (199, 199) to (0, 0) after another from (0, 0) to (199, 199)
- **THEN** the same 200 pixels are set

#### Scenario: Out of range draws nothing
- **WHEN** a program calls LINE with X1 = 320
- **THEN** no pixel changes

### Requirement: C can call LINE
`include/go65.h` MUST declare `k_line(x0, y0, x1, y1, color)`, and `lib/go65/kernal.s` MUST provide `_k_line`.

#### Scenario: The clock draws with it
- **WHEN** `examples/bin/clock.c` is built
- **THEN** it draws its rim, ticks, and hands with `k_line` and carries no line routine of its own
