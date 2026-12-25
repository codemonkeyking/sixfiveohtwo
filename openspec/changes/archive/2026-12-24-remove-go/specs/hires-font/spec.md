# Spec Delta

## MODIFIED Requirements

### Requirement: Bank 1 holds an 8×8 font for ASCII $20–$7E
After computer create, bank 1 `$F800`–`$FAFF` MUST hold 96 glyphs of 8 bytes each. Glyph for character `c` (`$20`–`$7F`) MUST start at `$F800 + (c − $20) × 8`. Each byte MUST be one pixel row, top first, bit 7 the leftmost pixel, a set bit being ink. The glyph for space and for `$7F` MUST be all zero. Create MUST NOT write other bank 1 bytes above `$16FF`.

#### Scenario: Letter A has ink
- **WHEN** a computer is created
- **THEN** bank 1 `$F800 + ($41 − $20) × 8` through `+7` are not all zero

#### Scenario: Space is blank
- **WHEN** a computer is created
- **THEN** bank 1 `$F800`–`$F807` are `$00`
