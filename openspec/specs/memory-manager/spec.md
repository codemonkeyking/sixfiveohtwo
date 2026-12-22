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
Command `$00` (stash) MUST copy `MMLEN` bytes from main `MMMAIN` to bank `MMBANK` at `MMOFF`. Command `$01` (fetch) MUST copy from the bank to main. Command `$02` (fill) MUST write `MMFILL` to `MMLEN` bank bytes from `MMOFF`. Command `$03` (move) MUST copy `MMLEN` bytes inside the bank from `MMOFF` to `MMDST` as if through a temporary buffer, so overlapping ranges keep their source. Command `$04` (copy) MUST copy `MMLEN` bytes from bank `MMBANK` at `MMOFF` to bank `MMDBANK` at `MMDST`; when the two banks are the same it MUST behave as move.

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
A command other than `$00`–`$04`, or an `MMBANK` other than 1–3, MUST move nothing. Command `$04` with an `MMDBANK` other than 1–3 MUST move nothing. A fetch MUST NOT write main `$0800`–`$09FF` or `$D000`–`$FFFF`: bytes aimed there MUST be dropped. After any command, a load from `MMCMD` MUST return `$00` when it ran and `$FF` when it was refused.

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

### Requirement: The kernal reaches the text bank through the memory manager
Kernal text routines MUST read and write the text bank only through the memory manager. They MUST NOT change RAMRD, RAMWRT, PAGE2, or `BANKSEL`. Each routine MUST leave the memory manager registers in an unspecified state, so a program MUST set every register it uses before each command.

#### Scenario: SCROLL uses moves and fills
- **GIVEN** a computer
- **WHEN** the program JSRs SCROLL
- **THEN** the text page moved up one row
- **AND** RAMRD and RAMWRT are off and `BANKSEL` is `$02`
