# Spec Delta

## MODIFIED Requirements

### Requirement: Text mode formats 24 lines of 80 glyphs
In text mode, formatting the text page MUST return 24 lines of 80 characters. Printable ASCII `$20`–`$7E` MUST appear as that character. Other glyphs MUST appear as `.`. Each cell MUST use its fg and bg nibbles from the RGBA table at text bank `$1300`. Formatting MUST NOT change processor memory or registers.

#### Scenario: A written letter is visible
- **GIVEN** a reset processor
- **AND** `"Hi"` is written at row 0 column 0 with foreground 7 and background 0
- **WHEN** the text page is formatted
- **THEN** the first two characters of the first line are `Hi`
- **AND** the formatted text has 24 lines

### Requirement: A mode register selects text or bitmap
The machine MUST expose a video mode value that selects at least text mode and bitmap mode. Text mode MUST remain the default after computer create. Changing the mode MUST NOT execute 6502 instructions.

#### Scenario: Default is text
- **WHEN** a computer is created
- **THEN** the video mode is text

#### Scenario: Bitmap can be selected
- **WHEN** the host or firmware sets bitmap mode
- **THEN** the video mode is bitmap
- **AND** processor registers are unchanged
