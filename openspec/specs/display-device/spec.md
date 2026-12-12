# display-device Specification

## Purpose

Lets a host display driver watch the glyph, color, and palette maps and repaint when those bytes change, without the launch program polling the text page after BRK.

## Requirements

### Requirement: Screen stores notify the display device
A store into glyph RAM `$0400`–`$0B7F`, color RAM `$D800`–`$DF7F`, palette `$E000`–`$E3FF`, aux pixels (RAMWRT window `$2000`–`$9FFF`), or mode byte `$28` MUST notify the attached display device. A store outside those ranges MUST NOT notify it.

#### Scenario: Glyph write is dirty
- **WHEN** the processor stores a byte at `$0400` with a display device attached
- **THEN** the device records that the picture is dirty

#### Scenario: Bitmap write is dirty
- **GIVEN** RAMWRT selects aux
- **WHEN** the processor stores a byte at `$2000` with a display device attached
- **THEN** the device records that the picture is dirty

#### Scenario: Zero page is not video
- **WHEN** the processor stores a byte at `$0000` with a display device attached
- **THEN** the device does not record a dirty picture from that store

### Requirement: Dirty video RAM is painted to the host
When the picture is dirty, the display device MUST paint according to `$28`: `$00` is the text page, `$01` is the 320×200 aux bitmap. After a successful paint, the picture MUST not stay dirty until another mapped store. When a window is attached, that paint MUST update the window. When no window is attached and the mode is text, the paint MUST NOT erase the host terminal before drawing; it MUST move the cursor to the home position and overwrite the page.

#### Scenario: Paint then clean
- **GIVEN** glyph `$0400` was stored with a device attached
- **WHEN** the device paints
- **THEN** the host output includes that glyph
- **AND** a second paint with no further mapped store does not require a new dirty mark

#### Scenario: In-place paint
- **GIVEN** glyph `$0400` was stored with a device attached and no text window
- **WHEN** the device paints
- **THEN** the host output does not contain CSI erase-display
- **AND** it contains a cursor-home sequence
- **AND** it includes that glyph

#### Scenario: Window paint
- **GIVEN** glyph `$0400` was stored with a device attached to a text window
- **AND** color `$D800` is `$17`
- **AND** `$28` is `$00`
- **WHEN** the device paints
- **THEN** the window shows that glyph with palette foreground 1 and background 7
- **AND** the paint does not require CSI sequences

#### Scenario: Bitmap window paint
- **GIVEN** `$28` is `$01`
- **AND** aux offset 0 was stored `$80` with a device attached to a window
- **WHEN** the device paints
- **THEN** the window shows pixel (0,0) using palette slot `$80`
