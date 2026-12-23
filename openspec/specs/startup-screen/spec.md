# startup-screen Specification

## Purpose

Greets a person who boots the OS shell in a window with a hires picture in the style of the status deck's first page, drawn by a 6502 program, without delaying scripted runs.

## Requirements

### Requirement: The picture follows the deck's first page
`splash` MUST draw on the 320×200 bitmap, over a ground of `#060A13`: a grid in perspective in the lower third, a horizon line above it in orange, the title `sixfiveohtwo` in the upper half, a description below the title, and a row of tags near the bottom.

#### Scenario: Finished picture
- **WHEN** `splash` has finished drawing
- **THEN** `VIDMOD` is 1 and the ground, grid, horizon, title, description and tags are each on the page, in that arrangement

#### Scenario: Colors of the deck
- **WHEN** the palette is read after the picture appears
- **THEN** the title and the plain tags are `#2CE6F2`, the horizon and one tag are based on `#FF9A3C`, and the description is `#9DB5C2`

### Requirement: The title has its own lettering
The title MUST be drawn in wide, square letters with cut corners and strokes at least 3 pixels thick, not in the hires font, and MUST be at least 260 pixels wide and centered within 2 pixels. A dimmer cyan glow MUST surround it.

#### Scenario: Glow around the letters
- **WHEN** the picture is finished
- **THEN** each pixel next to a title stroke is either stroke or glow, and the glow gets darker away from the stroke

### Requirement: The picture appears whole
The page MUST stay dark while the picture is drawn, and the picture MUST then fade in. The time from start to full brightness MUST be under 3 seconds at 1,023,000 Hz.

#### Scenario: Fade
- **WHEN** `splash` starts
- **THEN** no part of the picture is visible before the fade, and all of it is at full color within 3 seconds

### Requirement: A key or time ends the screen
`splash` MUST end at the first key press, also while it draws or fades, or 5 seconds after full brightness. The key MUST NOT reach the shell.

#### Scenario: Key press
- **WHEN** the operator presses `x` while the picture is shown
- **THEN** the prompt appears with an empty line

#### Scenario: No key
- **WHEN** no key is pressed
- **THEN** the prompt appears 5 seconds after the picture is at full brightness

### Requirement: The screen leaves the machine as it was
When `splash` ends, the text page MUST be blank except for the new prompt in the shell's color, and palette slots 0 to 255 MUST hold their boot values.

#### Scenario: Prompt after the screen
- **WHEN** `splash` ends
- **THEN** the prompt is on the top row, and the palette equals the one of a machine that never ran it

### Requirement: A window boot of the shell shows the screen
`go65 -root dir` in a window MUST run `splash` before the operator's first prompt when `dir` has `bin/splash` or `bin/splash.asm`. Without either it MUST boot to the prompt with no error.

#### Scenario: Boot with the program
- **WHEN** `go65 -root examples` opens its window
- **THEN** the picture is shown, and the prompt follows it

#### Scenario: Root without the program
- **WHEN** the root has a shell but no `splash`
- **THEN** the first prompt appears with nothing printed before it

### Requirement: Other runs do not show the screen
Headless sessions, sessions with no window, the monitor without `-root`, `.asm` file runs, and any launch with `-nosplash` MUST NOT show the startup screen.

#### Scenario: Flag
- **WHEN** `go65 -nosplash -root examples` opens its window
- **THEN** the first prompt appears at once

#### Scenario: Headless
- **WHEN** `go65 -headless -root examples` runs with piped input
- **THEN** its output is the same as before this change
