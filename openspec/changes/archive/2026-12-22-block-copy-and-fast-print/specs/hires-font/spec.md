# Spec Delta

## ADDED Requirements

### Requirement: HCHAR stays within a cycle limit
HCHAR MUST draw a glyph that lies fully on the page in at most 4,000 cycles, whether or not it paints the clear pixels. The pixels it draws MUST be the same as before.

#### Scenario: Measure a glyph
- **GIVEN** `A` at X = 20, Y = 10
- **WHEN** a test counts HCHAR's cycles with bit 7 of `$1D` clear, then set
- **THEN** each count is at most 4,000

#### Scenario: Ink equals the usual key
- **GIVEN** ink `$00`, then ink `$FF`, with bit 7 of `$1D` clear
- **WHEN** a program draws `A` over a page of `$33`
- **THEN** the ink pixels hold the ink color and the others stay `$33`
