# Spec Delta

## MODIFIED Requirements

### Requirement: go65 opens a text window on graphical file runs
When `go65` runs `.asm` files on a graphical session and headless mode is not asked for, it MUST attach a text window to the display device and flush that window when video RAM is dirty. It MUST NOT require stdin to be a TTY in order to open the window. When a window cannot be created, it MUST keep the TTY ANSI paint if stdin is a TTY, except that headless mode also requires stdout to be a TTY.

#### Scenario: Graphical assembly run
- **WHEN** `go65` runs an `.asm` file on a graphical session
- **THEN** a text window is attached to the display device

#### Scenario: Headless keeps ANSI
- **WHEN** `go65` runs an `.asm` file without a display
- **THEN** dirty video RAM still paints with TTY ANSI if stdin is a TTY
