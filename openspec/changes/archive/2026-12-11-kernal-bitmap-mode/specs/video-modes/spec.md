# Spec Delta

## ADDED Requirements

### Requirement: Bitmap pixels are 8-bit palette indexes
In bitmap mode, each pixel MUST be one byte 0–255 naming `$E000 + (index × 4)` RGBA on main. The plane MUST be 320×200 bytes (64 000) in the aux bank.

#### Scenario: Index 1 at origin
- **GIVEN** a computer in bitmap mode
- **AND** aux offset 0 is `$01`
- **AND** palette slot 1 is a known RGBA
- **WHEN** the bitmap is rasterized
- **THEN** pixel (0,0) uses palette slot 1

## MODIFIED Requirements

### Requirement: Bitmap mode has a framebuffer contract
Bitmap mode MUST be 320 pixels wide and 200 pixels tall. Each pixel MUST be 8 bits in the aux bank at offset `y × 320 + x` (0…63 999). Text mode MUST remain the 80×24 glyph and color planes on main. The host MUST produce an RGB image from aux and `$E000`–`$E3FF` when the mode is bitmap.

#### Scenario: Contract is readable
- **WHEN** a reader inspects the video-mode documentation
- **THEN** it names bitmap 320×200 8 bpp on the aux bank
- **AND** it names text mode as the 80×24 glyph and color planes already in the memory map

#### Scenario: Host can rasterize
- **GIVEN** a computer in bitmap mode
- **AND** aux offset 0 is `$05`
- **WHEN** the bitmap is rasterized
- **THEN** pixel (0,0) uses palette slot 5
