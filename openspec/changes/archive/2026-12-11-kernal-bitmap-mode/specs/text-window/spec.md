# Spec Delta

## ADDED Requirements

### Requirement: Bitmap mode shows the 320 by 200 aux plane
When `$28` is `$01`, the window MUST present 320×200 pixels from the aux bank. Each byte MUST select RGBA at `$E000 + (index × 4)`. It MUST NOT show the 80×24 glyph grid while `$28` is `$01`.

#### Scenario: Indexed pixel at origin
- **GIVEN** `$28` is `$01`
- **AND** aux offset 0 is `$02`
- **WHEN** the window paints
- **THEN** pixel (0,0) uses palette index 2
