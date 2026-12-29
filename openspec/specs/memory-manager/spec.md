# memory-manager Specification

## Purpose

A host-side memory manager in the I/O page that stashes, fetches, fills and moves bytes between main memory and the aux banks for the kernal and programs, without the window and without adding cycles.

## Requirements

### Requirement: The memory manager registers sit in the I/O page
A memory manager MUST answer at `$0880`–`$088B`: main address `MMMAIN` `$0880`/`$0881`, bank offset `MMOFF` `$0882`/`$0883`, bank `MMBANK` `$0884` (1–3), length `MMLEN` `$0885`/`$0886`, command `MMCMD` `$0887`, fill value `MMFILL` `$0888`, in-bank destination `MMDST` `$0889`/`$088A`, and destination bank `MMDBANK` `$088B` (1–3). Address registers MUST be little-endian. Each register MUST read back what was stored, and storing a register other than `MMCMD` MUST NOT move memory.

#### Scenario: Registers read back
- **GIVEN** a computer
- **WHEN** a program stores `$34` at `$0880` and `$12` at `$0881` and loads them back
- **THEN** the loads return `$34` and `$12`

#### Scenario: Destination bank reads back
- **GIVEN** a computer
- **WHEN** a program stores `$02` at `$088B` and loads it back
- **THEN** the load returns `$02`

### Requirement: A command runs at once
A store to `MMCMD` MUST carry out the command before the next instruction and MUST add no cycles. Offsets MUST wrap at 16 bits within the bank, and main addresses at 16 bits. A length of 0 MUST move nothing. The registers MUST keep their values after the command.

#### Scenario: Registers survive a command
- **GIVEN** `MMLEN` is 4
- **WHEN** a program stores `$02` at `MMCMD`
- **THEN** a load from `$D085` returns `$04`

### Requirement: Five commands move bank memory
Command `$00` (stash) MUST copy `MMLEN` bytes from main `MMMAIN` to bank `MMBANK` at `MMOFF`. Command `$01` (fetch) MUST copy from the bank to main. Command `$02` (fill) MUST write `MMFILL` to `MMLEN` bank bytes from `MMOFF`. Command `$03` (move) MUST copy `MMLEN` bytes inside the bank from `MMOFF` to `MMDST` as if through a temporary buffer, so overlapping ranges keep their source. Command `$04` (copy) MUST copy `MMLEN` bytes from bank `MMBANK` at `MMOFF` to bank `MMDBANK` at `MMDST`.

#### Scenario: Stash a glyph
- **GIVEN** a computer with main `$0026` holding `$70`
- **WHEN** a program sets `MMMAIN` `$0026`, `MMBANK` 1, `MMOFF` `$0B80`, `MMLEN` 1, and stores `$00` at `MMCMD`
- **THEN** text bank `$0B80` is `$70`
- **AND** the cycle total grew only by the program's own instructions

#### Scenario: Move scrolls with overlap
- **GIVEN** text bank `$0450` is `$41` and `$0400` is `$20`
- **WHEN** a program moves 1840 bytes in bank 1 from `$0450` to `$0400`
- **THEN** text bank `$0400` is `$41`

#### Scenario: Fill clears a page
- **WHEN** a program fills 1920 bytes of bank 1 from `$0400` with `$20`
- **THEN** text bank `$0400` and `$0B7F` are `$20`
- **AND** text bank `$0B80` is unchanged

#### Scenario: Copy between banks
- **GIVEN** bank 3 offsets `$0000` and `$F9FF` hold `$11` and `$22`, and bank 2 offset `$0000` holds `$FF`
- **WHEN** a program copies 64000 bytes from bank 3 `$0000` to bank 2 `$0000`
- **THEN** bank 2 offsets `$0000` and `$F9FF` are `$11` and `$22`
- **AND** bank 3 is unchanged
- **AND** the cycle total grew only by the program's own instructions

### Requirement: The memory manager refuses bad requests
A command other than `$00`–`$09`, or commands `$00`–`$04` with an `MMBANK` other than 1–3, MUST move nothing. Commands `$04` and `$07`–`$09` with an `MMDBANK` other than 1–3, and commands `$07`–`$09` with an `MMBANK` other than 0–3, MUST move nothing. A fetch, main move or main fill MUST NOT write main `$0800`–`$09FF` or `$D000`–`$FFFF`: bytes aimed there MUST be dropped. After any command, a load from `MMCMD` MUST return `$00` when it ran and `$FF` when it was refused.

#### Scenario: Bank 0 is refused
- **GIVEN** `MMBANK` is 0
- **WHEN** a program stores `$00` at `MMCMD`
- **THEN** no memory changes
- **AND** a load from `MMCMD` returns `$FF`

#### Scenario: Fetch does not write ROM
- **GIVEN** text bank `$0400`–`$0401` holds `$11 $22`
- **WHEN** a program fetches 2 bytes from bank 1 `$0400` to main `$CFFF`
- **THEN** main `$CFFF` is `$11`
- **AND** main `$D000` is unchanged

#### Scenario: Fetch does not write the I/O page
- **WHEN** a program fetches bank 1 bytes to main `$0870`
- **THEN** `BANKSEL` is unchanged

#### Scenario: Copy to bank 0 is refused
- **GIVEN** `MMDBANK` is 0 and bank 3 offset 0 holds `$11`
- **WHEN** a program stores `$04` at `MMCMD`
- **THEN** no memory changes
- **AND** a load from `MMCMD` returns `$FF`

#### Scenario: Main fill does not write the I/O page or ROM
- **WHEN** a program fills main `$07FF`–`$0A00`, then `$CFFF`–`$D000`, with `$55`
- **THEN** main `$07FF`, `$0A00` and `$CFFF` are `$55`
- **AND** the I/O page and `$D000` are unchanged

#### Scenario: Rectangle to main memory is refused
- **GIVEN** `MMDBANK` is 0
- **WHEN** a program stores `$07` at `MMCMD`
- **THEN** no memory changes
- **AND** a load from `MMCMD` returns `$FF`

#### Scenario: Packed draw to main memory is refused
- **WHEN** a program stores `$09` at `MMCMD` with `MMDBANK` 0
- **THEN** nothing moves and `MMCMD` reads `$FF`

### Requirement: The kernal reaches the text bank through the memory manager
Kernal text routines MUST read and write the text bank only through the memory manager. They MUST NOT change RAMRD, RAMWRT, PAGE2, or `BANKSEL`. Each routine MUST leave the memory manager registers in an unspecified state, so a program MUST set every register it uses before each command.

#### Scenario: SCROLL uses moves and fills
- **GIVEN** a computer
- **WHEN** the program JSRs SCROLL
- **THEN** the text page moved up one row
- **AND** RAMRD and RAMWRT are off and `BANKSEL` is `$02`

### Requirement: Rectangle registers sit at $0860
The memory manager MUST also answer at `$0860`–`$0865`: row count `MMROWS` `$0860`, source stride `MMSSTR` `$0861`/`$0862`, destination stride `MMDSTR` `$0863`/`$0864`, and see-through color `MMKEY` `$0865`. Strides MUST be little-endian. Each register MUST read back what was stored, and storing one MUST NOT move memory.

#### Scenario: Stride reads back
- **GIVEN** a computer
- **WHEN** a program stores `$40` at `$0861` and `$01` at `$0862` and loads them back
- **THEN** the loads return `$40` and `$01`

### Requirement: Command 5 moves main memory
Command `$05` MUST copy `MMLEN` bytes from main `MMMAIN` to main `MMDST` as if through a temporary buffer. Addresses MUST wrap at 16 bits. It MUST ignore the bank registers.

#### Scenario: Overlapping move
- **GIVEN** main `$3000`–`$3003` holds `$01 $02 $03 $04`
- **WHEN** a program moves 4 bytes from `$3000` to `$3001`
- **THEN** main `$3001`–`$3004` is `$01 $02 $03 $04`

### Requirement: Command 6 fills main memory
Command `$06` MUST write `MMFILL` to `MMLEN` main bytes from `MMMAIN`, wrapping at 16 bits. It MUST ignore the bank registers.

#### Scenario: Clear a block
- **WHEN** a program fills 512 bytes from main `$3000` with `$00`
- **THEN** main `$3000` and `$31FF` are `$00`
- **AND** main `$3200` is unchanged

### Requirement: Command 7 copies a rectangle
Command `$07` MUST copy `MMROWS` rows of `MMLEN` bytes from `MMOFF` in bank `MMBANK` to `MMDST` in bank `MMDBANK`, adding `MMSSTR` and `MMDSTR` to the offsets after each row. `MMBANK` 0 MUST read main memory. A row count or length of 0 MUST copy nothing. Overlapping rectangles with equal strides in one bank MUST keep their source.

#### Scenario: Rectangle between hires pages
- **GIVEN** bank 3 holds a 16 by 16 picture at offset 0 with stride 320
- **WHEN** a program copies it to bank 2 at `10*320+20` with both strides 320
- **THEN** bank 2 holds the picture at column 20, row 10
- **AND** every other byte of bank 2 is unchanged

#### Scenario: Packed picture in main memory
- **GIVEN** main `$3000` holds an 8 by 8 picture in 64 bytes
- **WHEN** a program copies it from `MMBANK` 0 with source stride 8 and destination stride 320
- **THEN** each of its rows is on its own row of the page

### Requirement: Command 8 skips one color
Command `$08` MUST copy as command `$07` does, but MUST leave the destination unchanged wherever the source byte equals `MMKEY`.

#### Scenario: Background shows through
- **GIVEN** bank 2 holds `$11` everywhere and a source row holds `$05 $00 $05`
- **WHEN** a program copies the row to bank 2 with command `$08` and `MMKEY` `$00`
- **THEN** the destination bytes are `$05 $11 $05`

### Requirement: MCOPY and MFILL work on main memory in one call
JSR `$E406` (MCOPY) MUST copy `$14`/`$15` bytes from the address in `$16`/`$17` to the address in `$18`/`$19`, overlap-safe. JSR `$E409` (MFILL) MUST write A to `$14`/`$15` bytes from the address in `$18`/`$19`. Both MUST keep X, Y and the zero-page arguments, and MUST work without a mounted root.

#### Scenario: Copy a block
- **GIVEN** main `$3000`–`$31FF` holds a pattern, and the arguments name `$3000`, `$4000` and 512 bytes
- **WHEN** a program JSRs `$E406`
- **THEN** main `$4000`–`$41FF` holds the pattern

#### Scenario: Clear a block
- **GIVEN** the arguments name `$4000` and 512 bytes and A is `$00`
- **WHEN** a program JSRs `$E409`
- **THEN** main `$4000`–`$41FF` is `$00`

### Requirement: MMPAL sits at $0866
The memory manager MUST also answer at `$0866` (`MMPAL`): bits 7–4 the palette row, bit 0 set to start each row at the low nibble, and bit 1 set to read pixels right to left. It MUST read back what was stored, and storing it MUST NOT move memory.

#### Scenario: MMPAL reads back
- **GIVEN** a computer
- **WHEN** a program stores `$31` at `$0866` and loads it back
- **THEN** the load returns `$31`

### Requirement: Command 9 expands packed pixels
Command `$09` MUST draw `MMROWS` rows of `MMLEN` pixels, one byte each, at `MMDST` in bank `MMDBANK`, from packed pixels at `MMOFF` in bank `MMBANK`. A source byte MUST hold two pixels, the high nibble on the left. A nonzero nibble n MUST be written as `MMPAL`'s palette row × 16 + n. After each row `MMSSTR` and `MMDSTR` MUST be added to the offsets. `MMBANK` 0 MUST read main memory.

#### Scenario: Palette row
- **GIVEN** bank 1 `$2000` holds `$12`
- **WHEN** a program draws 1 row of 2 pixels from there to bank 2 offset 0 with `MMPAL` `$30`
- **THEN** bank 2 offsets 0 and 1 are `$31` and `$32`

#### Scenario: Nothing to draw
- **WHEN** `MMROWS` or `MMLEN` is 0
- **THEN** command `$09` changes nothing

### Requirement: Command 9 leaves out color 0
Command `$09` MUST leave the destination byte unchanged wherever the source nibble is 0, whatever the palette row and `MMKEY` are.

#### Scenario: Background shows through
- **GIVEN** bank 2 holds `$11` everywhere and bank 1 `$2000` holds `$50`
- **WHEN** a program draws those 2 pixels to bank 2 offset 0 with `MMPAL` `$20`
- **THEN** bank 2 offsets 0 and 1 are `$25` and `$11`

### Requirement: Command 9 starts at either nibble and reads either way
With `MMPAL` bit 0 set, each row MUST start at the low nibble of its first byte. With bit 1 set, each next pixel MUST be the one to the left in the source, going from a high nibble to the low nibble of the byte before. Destination pixels MUST always run left to right.

#### Scenario: Odd start
- **GIVEN** bank 1 `$2000` holds `$12 $34`
- **WHEN** a program draws 3 pixels from `$2000` with `MMPAL` `$01`
- **THEN** the destination bytes are `$02 $03 $04`

#### Scenario: Right to left
- **GIVEN** bank 1 `$2000` holds `$12 $34`
- **WHEN** a program draws 4 pixels from `$2001` with `MMPAL` `$03`
- **THEN** the destination bytes are `$04 $03 $02 $01`

### Requirement: The memory manager follows the switches of the RAM under the ROM
Where a command reads main memory at `$D000`–`$FFFF`, it MUST read what a load there reads. Where it writes there, it MUST write the RAM while its write switch is on and drop the bytes while it is off.

#### Scenario: Copy to the RAM and back
- **GIVEN** a program with 16 bytes at `$3000` and a store to `$080B` made
- **WHEN** it copies them to `$D000` with command 5, stores to `$0809`, copies `$D000` to `$3100` and stores to `$0808`
- **THEN** `$3100` holds the 16 bytes

### Requirement: Copy within one bank behaves as move
When `MMBANK` and `MMDBANK` are the same, command `$04` (copy) MUST behave as command `$03` (move).

#### Scenario: Copy with overlap
- **GIVEN** text bank `$0450` is `$41` and `$0400` is `$20`
- **WHEN** a program copies 1840 bytes from bank 1 `$0450` to bank 1 `$0400`
- **THEN** text bank `$0400` is `$41`
