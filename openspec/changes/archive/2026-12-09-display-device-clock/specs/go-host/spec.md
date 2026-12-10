# Spec Delta

## ADDED Requirements

### Requirement: go65 uses the display device and clock instead of BRK polling
When `go65` runs `.asm` files on a TTY, it MUST attach the display device and pace GO with the CPU clock. It MUST NOT repaint the text page from a launch `showPage` helper on `BRK`, and MUST NOT sleep a fixed frame delay on `BRK`.

#### Scenario: No BRK slideshow
- **WHEN** a reader inspects the `go65` launch for assembly-file TTY runs
- **THEN** it does not call a launch-local text-page dump after each `BRK`
- **AND** it does not sleep a fixed 50 ms after each `BRK`

### Requirement: go65 exposes the clock rate
`go65` MUST accept a flag that sets the clock Hertz. Omitting the flag MUST keep the Apple IIe-class default.

#### Scenario: Default hz
- **WHEN** `go65` runs an `.asm` file without a rate flag
- **THEN** the clock rate is 1,023,000 Hz
