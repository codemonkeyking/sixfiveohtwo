# Spec Delta

## ADDED Requirements

### Requirement: FOVAL fills a clipped oval on aux
JSR `$FF00` MUST fill an axis-aligned oval whose center is `$12`/`$13` (X) and Y (row), horizontal radius `$18`/`$19`, vertical radius `$1A`, and color A. Pixels MUST be palette indexes on the aux plane. Coordinates outside 0–319 and 0–199 MUST be omitted. A zero radius MUST write the center pixel if it is on-screen. Equal radii MUST produce a disk.

#### Scenario: Disk at origin is visible
- **GIVEN** a computer with kernal loaded
- **AND** `$12`/`$13` are `$10 $00`
- **AND** Y is `$10`
- **AND** `$18`/`$19` are `$03 $00`
- **AND** `$1A` is `$03`
- **AND** A is `$0E`
- **WHEN** the program JSRs `$FF00`
- **THEN** aux `[16 × 320 + 16]` is `$0E`

#### Scenario: Off-screen pixels are skipped
- **GIVEN** a computer with kernal loaded
- **AND** `$12`/`$13` are `$00 $00`
- **AND** Y is `$00`
- **AND** `$18`/`$19` are `$05 $00`
- **AND** `$1A` is `$05`
- **AND** A is `$01`
- **WHEN** the program JSRs `$FF00`
- **THEN** aux offset 0 is `$01`
- **AND** no write occurs at a negative X
