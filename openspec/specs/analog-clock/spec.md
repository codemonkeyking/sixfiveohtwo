# analog-clock Specification

## Purpose

`clock` is a C example that shows the host's local time as an analog face with a digital date and time above it on the hires page.

## Requirements

### Requirement: The clock draws a face
`clock` MUST run from the OS shell as `/bin/clock.c`. It MUST switch to the bitmap, clear it, and draw a circular rim centered at column 160, row 110 with radius 80, and 12 hour ticks on that rim. The numbers 12, 3, 6, and 9 MUST be written in the hires font just outside the rim at the top, right, bottom, and left.

#### Scenario: Opening screen
- **GIVEN** the root has `bin/clock.c` from `examples/bin/clock.c`
- **WHEN** I enter the shell command `clock`
- **THEN** `VIDMOD` is 1
- **AND** the pixel at the 12 o'clock rim, column 160 row 30, is not 0
- **AND** the pixel at the center, column 160 row 110, is not 0 (the hands meet there)

### Requirement: Hands follow the host time
Each frame MUST store to `RTCSNAP` once and read hour, minute, and second from that snapshot. The second hand MUST point at `second * 6` degrees clockwise from 12, the minute hand at `minute * 6 + second / 10` degrees, and the hour hand at `(hour % 12) * 30 + minute / 2` degrees. The hands MUST differ in length (hour shortest, second longest) and color.

#### Scenario: Three o'clock
- **GIVEN** a host time of 03:00:00
- **WHEN** a frame is drawn
- **THEN** the hour hand has pixels to the right of the center on row 110
- **AND** the minute and second hands have pixels above the center on column 160

### Requirement: The date and time are written at the top
Row 0 of the hires page MUST show `YYYY-MM-DD HH:MM:SS` of the same snapshot, in the hires font, centered across the 320-pixel width. Each frame MUST repaint it over its background so no old digits remain.

#### Scenario: A known time
- **GIVEN** a host time of 2026-12-14 09:05:07
- **WHEN** a frame is drawn
- **THEN** the top line reads `2026-12-14 09:05:07`

### Requirement: One redraw a second, keys quit
The clock MUST redraw only when the second changes, and MUST show each frame with `k_frame()`. Any key MUST return the display to text mode, clear `KEYLAT`, and return to the shell.

#### Scenario: Quit
- **GIVEN** clock is running
- **WHEN** I press any key
- **THEN** `VIDMOD` is 0 and the shell prompt returns
