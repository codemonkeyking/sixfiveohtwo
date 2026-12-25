# Spec Delta

## MODIFIED Requirements

### Requirement: A window boot of the shell shows the screen
`six -root dir` in a window MUST run `splash` before the operator's first prompt when `dir` has `bin/splash` or `bin/splash.asm`. Without either it MUST boot to the prompt with no error.

#### Scenario: Boot with the program
- **WHEN** `six -root examples` opens its window
- **THEN** the picture is shown, and the prompt follows it

#### Scenario: Root without the program
- **WHEN** the root has a shell but no `splash`
- **THEN** the first prompt appears with nothing printed before it

### Requirement: Other runs do not show the screen
Headless sessions, sessions with no window, the monitor without `-root`, `.asm` file runs, and any launch with `-nosplash` MUST NOT show the startup screen.

#### Scenario: Flag
- **WHEN** `six -nosplash -root examples` opens its window
- **THEN** the first prompt appears at once

#### Scenario: Headless
- **WHEN** `six -headless -root examples` runs with piped input
- **THEN** its output is the same as before this change
