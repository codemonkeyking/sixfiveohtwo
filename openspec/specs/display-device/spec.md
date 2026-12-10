# display-device Specification

## Purpose

Lets a host display driver watch the glyph, color, and palette maps and repaint when those bytes change, without the launch program polling the text page after BRK.

## Requirements

### Requirement: Screen stores notify the display device
A store into glyph RAM `$0400`–`$0B7F`, color RAM `$D800`–`$DF7F`, or palette `$E000`–`$E03F` MUST notify the attached display device. A store outside those ranges MUST NOT notify it.

#### Scenario: Glyph write is dirty
- **WHEN** the processor stores a byte at `$0400` with a display device attached
- **THEN** the device records that the picture is dirty

#### Scenario: Zero page is not video
- **WHEN** the processor stores a byte at `$0000` with a display device attached
- **THEN** the device does not record a dirty picture from that store

### Requirement: Dirty video RAM is painted to the host
When the picture is dirty, the display device MUST paint the current text page to its host output. After a successful paint, the picture MUST not stay dirty until another mapped store.

#### Scenario: Paint then clean
- **GIVEN** glyph `$0400` was stored with a device attached
- **WHEN** the device paints
- **THEN** the host output includes that glyph
- **AND** a second paint with no further mapped store does not require a new dirty mark
