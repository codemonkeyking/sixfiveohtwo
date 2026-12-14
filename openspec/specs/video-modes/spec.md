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
Bitmap mode MUST be 320 pixels wide and 200 pixels tall. Each pixel MUST be 8 bits at offset `y × 320 + x` (0…63 999) of a hires bank. Text mode MUST remain the 80×24 glyph and color planes in the text bank. The host MUST produce an opaque RGB image from both hires banks and text bank `$1300`–`$16FF` when the mode is bitmap, with the shown bank blended over the other as the next requirement says.

#### Scenario: Contract is readable
- **WHEN** a reader inspects the video-mode documentation
- **THEN** it names bitmap 320×200 8 bpp with page 1 in bank 2 and page 2 in bank 3
- **AND** it names text mode as the 80×24 glyph and color planes in the text bank

#### Scenario: Host can rasterize
- **GIVEN** a computer in bitmap mode with PAGE2 off
- **AND** bank 2 offset 0 is `$05`
- **WHEN** the bitmap is rasterized
- **THEN** pixel (0,0) uses palette slot 5

### Requirement: The shown page is blended over the other page by palette alpha
For each pixel the host MUST composite the other hires bank's palette entry over opaque black using that entry's alpha, then the shown bank's entry over that result using the shown entry's alpha `a`, per channel as `(shown·a + under·(255 − a) + 127) / 255`. The result alpha MUST be 255. A shown entry with alpha 255 MUST show unchanged, so a program that leaves every palette alpha at 255 sees only the shown page. A shown entry with alpha 0 MUST show what is beneath it.

#### Scenario: Opaque pixels hide the other page
- **GIVEN** a computer in bitmap mode with PAGE2 off
- **AND** palette slots 5 and 6 are `(200,100,0,255)` and `(0,0,200,255)`
- **AND** bank 2 offset 0 is `$05` and bank 3 offset 0 is `$06`
- **WHEN** the bitmap is rasterized
- **THEN** pixel (0,0) is `(200,100,0,255)`

#### Scenario: Half alpha shows both pages
- **GIVEN** a computer in bitmap mode with PAGE2 off
- **AND** palette slot 5 is `(200,100,0,128)` and slot 6 is `(0,0,200,255)`
- **AND** bank 2 offset 0 is `$05` and bank 3 offset 0 is `$06`
- **WHEN** the bitmap is rasterized
- **THEN** pixel (0,0) is `(100,50,100,255)` within 1 per channel

#### Scenario: Alpha 0 shows the other page
- **GIVEN** a computer in bitmap mode with PAGE2 off
- **AND** palette slot 5 is `(200,100,0,0)` and slot 6 is `(0,0,200,255)`
- **AND** bank 2 offset 0 is `$05` and bank 3 offset 0 is `$06`
- **WHEN** the bitmap is rasterized
- **THEN** pixel (0,0) is `(0,0,200,255)`

#### Scenario: The other page blends over black
- **GIVEN** a computer in bitmap mode with PAGE2 off
- **AND** palette slot 5 is `(200,100,0,0)` and slot 6 is `(200,200,200,128)`
- **AND** bank 2 offset 0 is `$05` and bank 3 offset 0 is `$06`
- **WHEN** the bitmap is rasterized
- **THEN** pixel (0,0) is `(100,100,100,255)` within 1 per channel

#### Scenario: PAGE2 swaps the layers
- **GIVEN** the same pages and palette as the half-alpha scenario
- **WHEN** PAGE2 is turned on and the bitmap is rasterized
- **THEN** pixel (0,0) is `(0,0,200,255)`
