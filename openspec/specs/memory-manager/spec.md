# memory-manager Specification

## Purpose

A host-side memory manager in the I/O page that stashes, fetches, fills and moves bytes between main memory and the aux banks for the kernal and programs, without the window and without adding cycles.

## Requirements

### Requirement: The memory manager registers sit in the I/O page
A memory manager MUST answer at `$D080`–`$D08A`: main address `MMMAIN` `$D080`/`$D081`, bank offset `MMOFF` `$D082`/`$D083`, bank `MMBANK` `$D084` (1–3), length `MMLEN` `$D085`/`$D086`, command `MMCMD` `$D087`, fill value `MMFILL` `$D088`, and in-bank destination `MMDST` `$D089`/`$D08A`. Address registers MUST be little-endian. Each register MUST read back what was stored, and storing a register other than `MMCMD` MUST NOT move memory.

#### Scenario: Registers read back
- **GIVEN** a computer
- **WHEN** a program stores `$34` at `$D080` and `$12` at `$D081` and loads them back
- **THEN** the loads return `$34` and `$12`

### Requirement: A command runs at once
A store to `MMCMD` MUST carry out the command before the next instruction and MUST add no cycles. Offsets MUST wrap at 16 bits within the bank, and main addresses at 16 bits. A length of 0 MUST move nothing. The registers MUST keep their values after the command.

#### Scenario: Registers survive a command
- **GIVEN** `MMLEN` is 4
- **WHEN** a program stores `$02` at `MMCMD`
- **THEN** a load from `$D085` returns `$04`

### Requirement: Four commands move bank memory
Command `$00` (stash) MUST copy `MMLEN` bytes from main `MMMAIN` to bank `MMBANK` at `MMOFF`. Command `$01` (fetch) MUST copy from the bank to main. Command `$02` (fill) MUST write `MMFILL` to `MMLEN` bank bytes from `MMOFF`. Command `$03` (move) MUST copy `MMLEN` bytes inside the bank from `MMOFF` to `MMDST` as if through a temporary buffer, so overlapping ranges keep their source.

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

### Requirement: The memory manager refuses bad requests
A command other than `$00`–`$03`, or an `MMBANK` other than 1–3, MUST move nothing. A fetch MUST NOT write main `$D000`–`$FFFF`: bytes aimed there MUST be dropped. After any command, a load from `MMCMD` MUST return `$00` when it ran and `$FF` when it was refused.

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

### Requirement: The kernal reaches the text bank through the memory manager
Kernal text routines MUST read and write the text bank only through the memory manager. They MUST NOT change RAMRD, RAMWRT, PAGE2, or `BANKSEL`. Each routine MUST leave the memory manager registers in an unspecified state, so a program MUST set every register it uses before each command.

#### Scenario: SCROLL uses moves and fills
- **GIVEN** a computer
- **WHEN** the program JSRs SCROLL
- **THEN** the text page moved up one row
- **AND** RAMRD and RAMWRT are off and `BANKSEL` is `$02`
