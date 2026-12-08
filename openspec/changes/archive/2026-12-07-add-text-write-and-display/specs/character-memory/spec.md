# Spec Delta

## MODIFIED Requirements

### Requirement: Glyphs at $0400 and colors at $D800
Glyphs MUST occupy `$0400` through `$0B7F` (80×24, one byte per cell). Color RAM MUST occupy `$D800` through `$DF7F` at the same index. The color byte high nibble is foreground 0–15 and the low nibble is background 0–15. Each index MUST select RGBA at `$E000 + (n × 4)`. Row `r` column `c` MUST use index `(r × 80) + c`. There MUST be no LORES, HIRES, or Apple AUX mapping.

#### Scenario: Home cell
- **GIVEN** a reset processor
- **WHEN** a cell is written at row 0 column 0 with glyph `$41` and color `$07`
- **THEN** memory `$0400` is `$41`
- **AND** memory `$0401` is `$00`
- **AND** memory `$D800` is `$07`

#### Scenario: Last cell
- **WHEN** the glyph address of row 23 column 79 is computed
- **THEN** it is `$0B7F`
- **AND** the color address is `$DF7F`

### Requirement: Row copy moves both planes including overlap
Copying `n` rows MUST copy `n × 80` glyph bytes and `n × 80` color bytes. Overlapping ranges MUST keep the source cells (scroll). Copy MUST NOT change registers or the cycle total.

#### Scenario: Copy one row down
- **GIVEN** row 0 column 0 holds glyph `$41` color `$07`
- **WHEN** 1 row is copied from row 0 to row 1
- **THEN** memory `$0450` is `$41`
- **AND** memory `$D850` is `$07`
