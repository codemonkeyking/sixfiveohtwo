# Spec Delta

## ADDED Requirements

### Requirement: A program can read the wheel
`MOUWHL` (`$08EB`) MUST read how many rows the wheel turned since the last store to it, as a signed byte that is more than 0 for down and stops at -128 and 127. Parts of a row MUST add up. The wheel MUST count only while the pointer is on the picture. When a program ends it MUST be `$00`.

#### Scenario: A trackpad moves by half a row
- **GIVEN** the pointer is on the picture
- **WHEN** the operator scrolls half a row down twice
- **THEN** `$08EB` reads `$01`

### Requirement: The mouse can type a key
While `MOUCTL` (`$08EC`) bit 0 is 1, a button that goes down and a turn of the wheel by a row MUST type `$1D`, once until a store to `MOUHIT` or `MOUWHL`. While it is 0 the mouse MUST type nothing. When a program ends it MUST be 0.

#### Scenario: A fast turn
- **GIVEN** a program that has stored `$01` to `$08EC` and waits for a key
- **WHEN** the wheel turns by ten rows, one after the other
- **THEN** the program gets one key `$1D`, and `$08EB` reads the rows so far

### Requirement: A gamepad works the joystick
In a window on macOS the left stick, from half of its way, and the cross of any gamepad MUST be the directions of `JOYSTK`, and its four right-hand buttons fire, together with the keys. A gamepad MUST type nothing. When it is taken away, what it held MUST be released.

#### Scenario: The stick leans
- **GIVEN** a gamepad whose left stick leans up and left
- **WHEN** a program loads `$08E0`
- **THEN** it reads `$05`

## MODIFIED Requirements

### Requirement: The keyboard and mouse of the window drive the port
In a window the arrow keys MUST be the directions and the space bar fire. A button MUST count only if it went down on the picture. When the window loses the focus, the keys and the buttons MUST be released. Without a window the port MUST read `$00`.

#### Scenario: A held key repeats
- **GIVEN** the left arrow is held and the system repeats it
- **WHEN** a program clears `JOYHIT` and loads both registers
- **THEN** `$08E0` reads `$04` and `$08E1` reads `$00`

#### Scenario: Another window comes to the front
- **GIVEN** the left arrow is held
- **WHEN** the window loses the focus
- **THEN** `$08E0` reads `$00`
