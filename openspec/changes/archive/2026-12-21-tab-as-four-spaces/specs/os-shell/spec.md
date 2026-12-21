# Spec Delta

## ADDED Requirements

### Requirement: Tab inserts spaces in the line editor
When the operator presses Tab (`$09`) in the shell line editor, the shell MUST insert 1 to 4 space bytes into the line buffer, advancing to the next column that is a multiple of 4, and MUST echo the spaces on the screen. At column 0 it MUST insert 4 spaces. The Tab key MUST NOT insert a `$09` byte into the buffer. When the buffer cannot hold the spaces (254-byte limit), the Tab MUST be ignored.

#### Scenario: Tab at the start of a line
- **GIVEN** a shell prompt
- **WHEN** the operator presses Tab then types `hello` and presses Return
- **THEN** the command line is `    hello` (4 leading spaces)

#### Scenario: Tab after one character
- **GIVEN** a shell prompt
- **WHEN** the operator types `a`, presses Tab, types `b`, and presses Return
- **THEN** the command line is `a   b` (3 spaces between `a` and `b`)

#### Scenario: Tab near the buffer limit
- **GIVEN** a shell prompt with 253 characters already typed
- **WHEN** the operator presses Tab
- **THEN** the buffer stays at 253 characters and no space is inserted
