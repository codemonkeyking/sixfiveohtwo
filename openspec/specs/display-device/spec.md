# display-device Specification

## Purpose

Lets a host display driver watch the glyph, color, and palette maps and repaint when those bytes change, without the launch program polling the text page after BRK.

## Requirements

### Requirement: Screen stores notify the display device
A store that lands in text bank `$0400`–`$16FF`, in either hires bank, or at mode byte `$28` MUST notify the attached display device, because the hires page that is not shown can show through the shown one. A store outside those MUST NOT notify it, including main memory `$0400`–`$16FF`.

#### Scenario: Glyph write is dirty
- **GIVEN** BANKSEL selects bank 1 and RAMWRT is on
- **WHEN** the processor stores a byte at `$2400` with a display device attached
- **THEN** the device records that the picture is dirty

#### Scenario: Bitmap write is dirty
- **GIVEN** PAGE2 is off, BANKSEL selects bank 2, and RAMWRT is on
- **WHEN** the processor stores a byte at `$2000` with a display device attached
- **THEN** the device records that the picture is dirty

#### Scenario: Hidden page write is dirty
- **GIVEN** PAGE2 is off, BANKSEL selects bank 3, and RAMWRT is on
- **WHEN** the processor stores a byte at `$2000` with a display device attached
- **THEN** the device records that the picture is dirty

#### Scenario: Main RAM is not video
- **WHEN** the processor stores a byte at main `$0400` with RAMWRT off and a display device attached
- **THEN** the device does not record a dirty picture from that store

#### Scenario: Zero page is not video
- **WHEN** the processor stores a byte at `$0000` with a display device attached
- **THEN** the device does not record a dirty picture from that store

### Requirement: Dirty video RAM is painted to the host
When the picture is dirty, the display device MUST paint according to `$28`: `$00` is the text page in the text bank, `$01` is the 320×200 shown hires bank. After a successful paint, the picture MUST not stay dirty until another mapped store. When a window is attached, that paint MUST update the window. When no window is attached and the mode is text, the paint MUST NOT erase the host terminal before drawing; it MUST move the cursor to the home position and overwrite the page.

#### Scenario: Paint then clean
- **GIVEN** text bank glyph `$0400` was stored with a device attached
- **WHEN** the device paints
- **THEN** the host output includes that glyph
- **AND** a second paint with no further mapped store does not require a new dirty mark

#### Scenario: In-place paint
- **GIVEN** text bank glyph `$0400` was stored with a device attached and no text window
- **WHEN** the device paints
- **THEN** the host output does not contain CSI erase-display
- **AND** it contains a cursor-home sequence
- **AND** it includes that glyph

#### Scenario: Window paint
- **GIVEN** text bank glyph `$0400` was stored with a device attached to a text window
- **AND** text bank color `$0B80` is `$17`
- **AND** `$28` is `$00`
- **WHEN** the device paints
- **THEN** the window shows that glyph with palette foreground 1 and background 7
- **AND** the paint does not require CSI sequences

#### Scenario: Bitmap window paint
- **GIVEN** `$28` is `$01` and PAGE2 is off
- **AND** bank 2 offset 0 was stored `$80` with a device attached to a window
- **WHEN** the device paints
- **THEN** the window shows pixel (0,0) using palette slot `$80`
