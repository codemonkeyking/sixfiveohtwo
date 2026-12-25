# Spec Delta

## ADDED Requirements

### Requirement: The icon looks like the startup screen
The icon MUST be a square tile with round corners and transparent outside them, with the ground `#060A13`, the characters `65` in `#2CE6F2` with a dimmer glow around them, and below them a horizon line in `#FF9A3C`. From 64 pixels up it MUST also show a grid below the horizon. It MUST be available at every size from 16 to 1024 pixels.

#### Scenario: Large icon
- **WHEN** the icon is made at 512 pixels
- **THEN** its corners are transparent, and the ground, the characters, their glow, the horizon and the grid are each on it, in that arrangement

#### Scenario: Small icon
- **WHEN** the icon is made at 32 pixels
- **THEN** the characters and the horizon are on it, and the grid is not

### Requirement: The Dock shows the icon
On macOS the Dock MUST show the icon of `six` in place of the generic picture while the window is open.

#### Scenario: Window on macOS
- **WHEN** `six -root examples` opens its window on macOS
- **THEN** its tile in the Dock shows the icon

### Requirement: An X11 window carries the icon
On Linux with X11 the window MUST give the icon to the window manager.

#### Scenario: Window on X11
- **WHEN** `six -root examples` opens its window on X11
- **THEN** the window has the icon as its window icon

### Requirement: The icon never stops a run
A run without a window MUST NOT appear in the Dock because of the icon. If the icon cannot be shown, the window MUST open and work without it, and print no error.

#### Scenario: Headless run
- **WHEN** `six -headless examples/hello.asm` runs on macOS
- **THEN** no tile appears in the Dock

#### Scenario: Wayland
- **WHEN** the window opens on Wayland, where a program cannot set its icon
- **THEN** the window works as before
