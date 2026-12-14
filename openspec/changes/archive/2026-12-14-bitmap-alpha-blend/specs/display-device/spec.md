## MODIFIED Requirements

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
