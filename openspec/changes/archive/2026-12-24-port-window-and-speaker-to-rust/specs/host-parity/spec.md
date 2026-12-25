# Delta for host-parity

## ADDED Requirements

### Requirement: Both programs have a window
Where the Go program opens a window, the Rust program MUST open one with the same characters, colors, bitmap pixels and title, and the same key bytes. The font, the size of the window and the scaling MAY differ. When no window can be opened, it MUST use the terminal.

#### Scenario: Text page
- **GIVEN** text bank glyph `$0400` is `$41` and text bank color `$0B80` is `$17`
- **WHEN** the Rust window paints
- **THEN** the first cell shows `A` in palette color 1 on palette color 7

#### Scenario: Editing keys
- **WHEN** the Rust window receives Escape, Backspace, an arrow, Page Up, Insert, Tab, Ctrl+F or Ctrl+D
- **THEN** the program reads the same byte as from the Go window

#### Scenario: Startup screen
- **WHEN** the Rust program boots the shell in a window with a root that has `/bin/splash.asm`
- **THEN** the screen runs once before the first line of the operator
- **AND** with `-nosplash` it does not run

#### Scenario: No display
- **WHEN** no window can be opened
- **THEN** the run goes on in the terminal

### Requirement: The Rust window draws sharp text
The Rust window MUST draw the characters of the text page from an outline font at the resolution of the display, and keep the shape of the text page and of the bitmap when its size changes.

#### Scenario: Display with two pixels to a point
- **WHEN** the window opens on it
- **THEN** each character is drawn in a cell of 16×32 pixels, not enlarged from a smaller one

#### Scenario: Wide window
- **WHEN** the operator makes the window wider than the picture
- **THEN** the picture stays centered with black beside it

### Requirement: Closing the Rust window ends the run
When the operator closes the window or quits the application, the Rust program MUST end the run at the next slice, frame or wait for a key, and MUST finish the files it records.

#### Scenario: Program that never reads keys
- **GIVEN** a program in a window that loops without BRK
- **WHEN** the operator closes the window
- **THEN** the process ends, and a `-wav` file is complete

### Requirement: Ctrl+C in the Rust window
Ctrl+C in the window MUST stop a program that the shell runs, and MUST close the window at any other time.

#### Scenario: Endless program
- **GIVEN** a shell in the window that runs an endless loop
- **WHEN** the operator types Ctrl+C
- **THEN** the shell prints `interrupted` and its prompt

#### Scenario: At the prompt
- **WHEN** the operator types Ctrl+C at the prompt
- **THEN** the program ends

### Requirement: Both programs are heard
A run with a window MUST play its sound on the default output in the Rust program too, with no silence added inside a sound and no change to the output's sample rate. If there is no output, the run MUST go on after one warning. Headless runs MUST NOT open one.

#### Scenario: Song
- **WHEN** a window run plays a steady tone for a minute, with one frame a second 50 ms late
- **THEN** there is no silence in the tone

#### Scenario: Output with another rate
- **GIVEN** an output that runs at 48,000 samples a second
- **WHEN** a tone of 1,000 Hz is played
- **THEN** the output gets a tone of 1,000 Hz with the same loudness
