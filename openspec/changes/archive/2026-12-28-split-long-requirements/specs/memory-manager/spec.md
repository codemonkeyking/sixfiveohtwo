# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

### Requirement: Copy within one bank behaves as move
When `MMBANK` and `MMDBANK` are the same, command `$04` (copy) MUST behave as command `$03` (move).

#### Scenario: Copy with overlap
- **GIVEN** text bank `$0450` is `$41` and `$0400` is `$20`
- **WHEN** a program copies 1840 bytes from bank 1 `$0450` to bank 1 `$0400`
- **THEN** text bank `$0400` is `$41`
