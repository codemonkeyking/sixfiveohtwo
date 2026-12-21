## MODIFIED Requirements

### Requirement: Insert mode edits text
In insert mode a printable key MUST insert at the cursor, Tab MUST insert spaces at the cursor up to the next column that is a multiple of 4 (1 to 4 spaces), Return MUST split the line at the cursor, and Backspace MUST delete the character left of the cursor, joining with the previous line at column 0. Escape MUST return to normal mode with the cursor one column left, not before column 0. Tab in replace mode MUST leave the buffer unchanged.

#### Scenario: Type then escape
- **GIVEN** an empty buffer
- **WHEN** the operator presses `i`, types `RTS`, then Escape
- **THEN** line 1 is `RTS`, the cursor is at column 2 in normal mode, and the status line shows `[+]`

#### Scenario: Backspace joins lines
- **GIVEN** the buffer `NOP\nRTS\n` in insert mode at line 2 column 0
- **WHEN** the operator presses Backspace
- **THEN** line 1 is `NOPRTS` and the cursor is at column 3

#### Scenario: Tab at column 0 inserts four spaces
- **GIVEN** an empty buffer in insert mode
- **WHEN** the operator presses Tab and types `X`
- **THEN** line 1 is four spaces then `X`, and the cursor is at column 5

#### Scenario: Tab aligns to the next stop
- **GIVEN** insert mode after typing `AB`
- **WHEN** the operator presses Tab and types `X`
- **THEN** line 1 is `AB`, two spaces, then `X`, with `X` at column 4

#### Scenario: Tab on a stop moves a full stop
- **GIVEN** insert mode after typing `ABCD`
- **WHEN** the operator presses Tab
- **THEN** four spaces are inserted and the cursor is at column 8

#### Scenario: Tab in replace mode does nothing
- **GIVEN** replace mode on the line `ABC`
- **WHEN** the operator presses Tab
- **THEN** line 1 is still `ABC`
