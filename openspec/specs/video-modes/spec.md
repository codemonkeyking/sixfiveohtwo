# video-modes Specification

## Purpose

Gives the Go host a display that shows the existing 80×24 colored text page and a mode contract for later bitmap and mixed graphics like other 6502 eight-bit machines.

## Requirements

### Requirement: Text mode formats 24 lines of 80 glyphs
In text mode, formatting the text page MUST return 24 lines of 80 characters. Printable ASCII `$20`–`$7E` MUST appear as that character. Other glyphs MUST appear as `.`. Each cell MUST use its fg and bg nibbles from the RGBA table at text bank `$1300`. Formatting MUST NOT change processor memory or registers.

#### Scenario: A written letter is visible
- **GIVEN** a reset Go processor
- **AND** `"Hi"` is written at row 0 column 0 with foreground 7 and background 0
- **WHEN** the text page is formatted
- **THEN** the first two characters of the first line are `Hi`
- **AND** the formatted text has 24 lines

### Requirement: A mode register selects text or bitmap
The machine MUST expose a video mode value that selects at least text mode and bitmap mode. Text mode MUST remain the default after computer create. Changing the mode MUST NOT execute 6502 instructions.

#### Scenario: Default is text
- **WHEN** a Go computer is created
- **THEN** the video mode is text

#### Scenario: Bitmap can be selected
- **WHEN** the host or firmware sets bitmap mode
- **THEN** the video mode is bitmap
- **AND** processor registers are unchanged

### Requirement: Bitmap pixels are 8-bit palette indexes
In bitmap mode, each pixel MUST be one byte 0–255 naming RGBA at text bank `$1300 + (index × 4)`. Each hires page MUST be 320×200 bytes (64 000) in its own aux bank: page 1 in bank 2 and page 2 in bank 3.

#### Scenario: Index 1 at origin
- **GIVEN** a computer in bitmap mode with PAGE2 off
- **AND** bank 2 offset 0 is `$01`
- **AND** palette slot 1 is a known RGBA
- **WHEN** the bitmap is rasterized
- **THEN** pixel (0,0) uses palette slot 1

### Requirement: Bitmap mode has a framebuffer contract
Bitmap mode MUST be 320 pixels wide and 200 pixels tall. Each pixel MUST be 8 bits at offset `y × 320 + x` (0…63 999) of the shown hires bank. Text mode MUST remain the 80×24 glyph and color planes in the text bank. The host MUST produce an RGB image from the shown hires bank and text bank `$1300`–`$16FF` when the mode is bitmap.

#### Scenario: Contract is readable
- **WHEN** a reader inspects the video-mode documentation
- **THEN** it names bitmap 320×200 8 bpp with page 1 in bank 2 and page 2 in bank 3
- **AND** it names text mode as the 80×24 glyph and color planes in the text bank

#### Scenario: Host can rasterize
- **GIVEN** a computer in bitmap mode with PAGE2 off
- **AND** bank 2 offset 0 is `$05`
- **WHEN** the bitmap is rasterized
- **THEN** pixel (0,0) uses palette slot 5

