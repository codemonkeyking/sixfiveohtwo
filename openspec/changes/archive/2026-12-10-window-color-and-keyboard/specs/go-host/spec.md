# Spec Delta

## MODIFIED Requirements

### Requirement: go65 opens a text window on graphical file runs
When `go65` runs `.asm` files on a graphical session, it MUST attach a text window to the display device and flush that window when video RAM is dirty. It MUST NOT require stdin to be a TTY in order to open the window. When a window cannot be created, it MUST keep the TTY ANSI paint if stdin is a TTY.

#### Scenario: Graphical assembly run
- **WHEN** `go65` runs an `.asm` file on a graphical session
- **THEN** a text window is attached to the display device

#### Scenario: Headless keeps ANSI
- **WHEN** `go65` runs an `.asm` file without a display
- **THEN** dirty video RAM still paints with TTY ANSI if stdin is a TTY

## ADDED Requirements

### Requirement: go65 RDKEY uses window keys
When a loaded `.asm` run pauses at RDKEY and a text window is attached, `go65` MUST fill `$27` from the window. It MUST NOT require a TTY read for that key.

#### Scenario: Window key then resume
- **GIVEN** a file run paused at `$FD0C` with a text window attached and `$27` empty
- **WHEN** the window supplies `$31`
- **THEN** `$27` is `$B1`
- **AND** execution continues
