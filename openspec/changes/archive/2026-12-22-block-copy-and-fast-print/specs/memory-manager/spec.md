# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: The memory manager refuses bad requests
A command other than `$00`–`$08`, or commands `$00`–`$04` with an `MMBANK` other than 1–3, MUST move nothing. Commands `$04`, `$07` and `$08` with an `MMDBANK` other than 1–3, and commands `$07` and `$08` with an `MMBANK` other than 0–3, MUST move nothing. A fetch, main move or main fill MUST NOT write main `$0800`–`$09FF` or `$D000`–`$FFFF`: bytes aimed there MUST be dropped. After any command, a load from `MMCMD` MUST return `$00` when it ran and `$FF` when it was refused.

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
