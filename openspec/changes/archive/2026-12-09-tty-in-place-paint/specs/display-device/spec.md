# Spec Delta

## MODIFIED Requirements

### Requirement: Dirty video RAM is painted to the host
When the picture is dirty, the display device MUST paint the current text page to its host output. After a successful paint, the picture MUST not stay dirty until another mapped store. The paint MUST NOT erase the host terminal before drawing; it MUST move the cursor to the home position and overwrite the page.

#### Scenario: Paint then clean
- **GIVEN** glyph `$0400` was stored with a device attached
- **WHEN** the device paints
- **THEN** the host output includes that glyph
- **AND** a second paint with no further mapped store does not require a new dirty mark

#### Scenario: In-place paint
- **GIVEN** glyph `$0400` was stored with a device attached
- **WHEN** the device paints
- **THEN** the host output does not contain CSI erase-display
- **AND** it contains a cursor-home sequence
- **AND** it includes that glyph
