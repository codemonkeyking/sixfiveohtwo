# joystick-mouse Specification

## Purpose

What a program can read of the operator's hands: the directions and fire that are held, as on a joystick, and the mouse, in registers on the I/O page that the window drives.

## Requirements

### Requirement: A program can read which directions are held
`JOYSTK` (`$08E0`) MUST read bits 0–4 as up, down, left, right and fire, each 1 while it is held. `JOYHIT` (`$08E1`) MUST read the same bits for what was pressed since the last store to it, also if it was released again. A store of any value MUST clear `JOYHIT`. Loads MUST NOT change either.

#### Scenario: A tap between two frames
- **GIVEN** fire is pressed and released
- **WHEN** a program loads `$08E0` and `$08E1`, stores to `$08E1` and loads it again
- **THEN** it reads `$00`, `$10` and `$00`

#### Scenario: Two directions
- **GIVEN** up and right are held
- **WHEN** a program loads `$08E0`
- **THEN** it reads `$09`

### Requirement: A program can read the mouse
`MOUBTN` (`$08E4`) MUST read bits 0–2 as the left, right and middle button, 1 while held, and bit 7 as 1 while the pointer is on the picture. `MOUHIT` (`$08E5`) MUST work as `JOYHIT` does for the buttons. A load of `MOUX` (`$08E6`) MUST capture the place, which `$08E7` (high byte), `MOUY` (`$08E8`), `MOUCOL` (`$08E9`) and `MOUROW` (`$08EA`) then hold: a hires pixel of 320×200 and a text cell of 80×24. Off the picture the last place MUST stay.

#### Scenario: The last pixel
- **GIVEN** the pointer is in the lower right corner of the picture
- **WHEN** a program loads `$08E6` to `$08EA`
- **THEN** it reads 319, 199, 79 and 23

#### Scenario: The pointer moves between two loads
- **GIVEN** a program has loaded `$08E6`
- **WHEN** the pointer moves and the program loads `$08E7` to `$08EA`
- **THEN** it reads the place of the first load

### Requirement: The keyboard and mouse of the window drive the port
In a window the arrow keys MUST be the directions and the space bar fire. A button MUST count only if it went down on the picture. When the window loses the focus, everything MUST be released. Without a window the port MUST read `$00`.

#### Scenario: A held key repeats
- **GIVEN** the left arrow is held and the system repeats it
- **WHEN** a program clears `JOYHIT` and loads both registers
- **THEN** `$08E0` reads `$04` and `$08E1` reads `$00`

#### Scenario: Another window comes to the front
- **GIVEN** the left arrow is held
- **WHEN** the window loses the focus
- **THEN** `$08E0` reads `$00`

### Requirement: The keys of the stick can be kept from the keyboard
While `JOYCTL` (`$08E2`) bit 0 is 1, the arrow keys and the space bar MUST NOT be typed. While it is 0 they MUST both work the stick and be typed. When a program or a monitor GO ends, `JOYCTL`, `JOYHIT` and `MOUHIT` MUST be `$00`.

#### Scenario: A game that reads only the stick
- **GIVEN** a program that has stored `$01` to `$08E2`
- **WHEN** the operator holds an arrow key and the program ends
- **THEN** no arrow reaches the shell's line while the program ran
- **AND** the next arrow is typed again

### Requirement: Examples use the port
`swarm` MUST move its ship while a direction is held and stop it at the release, and fire while fire is held. Its keys MUST keep working in a terminal. `examples/paint.asm` MUST draw where the mouse moves with the left button held.

#### Scenario: Release stops the ship
- **GIVEN** a game of `swarm` with left held
- **WHEN** left is released
- **THEN** the ship stays where it is
