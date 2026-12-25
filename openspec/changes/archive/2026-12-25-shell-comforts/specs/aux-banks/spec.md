# Spec Delta

## MODIFIED Requirements

### Requirement: Three aux banks hold video memory
A created computer MUST have three 64KiB aux banks besides main memory. Bank 1, the text bank, MUST hold the glyphs at `$0400`–`$0B7F`, the colors at `$0B80`–`$12FF`, the palette at `$1300`–`$16FF`, 32 sprites at `$2000`–`$2FFF`, and 64 turned pictures at `$3000`–`$77FF`; no other part of bank 1 is reserved for unimplemented features, and `$0000`–`$03FF`, `$1700`–`$1FFF`, `$F000`–`$F502`, `$F600`–`$F7FF` and `$FC00`–`$FFFF` MUST belong to the OS shell. Bank 2 MUST hold hires page 1 and bank 3 MUST hold hires page 2, each a 320×200 picture at offsets 0–63999.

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
