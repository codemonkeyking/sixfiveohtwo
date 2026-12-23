# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
