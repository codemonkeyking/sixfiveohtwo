# Spec Delta

## ADDED Requirements

### Requirement: E opens a file in the editor
The command `E path` MUST start the resident editor on that path. When the editor quits, the monitor MUST print its `*` prompt and accept commands again.

#### Scenario: Edit then return
- **WHEN** the operator enters `E t.asm` and then `:q` in the editor
- **THEN** the `*` prompt returns

### Requirement: Incomplete E is rejected
`E` without a path MUST print an error and leave memory and registers unchanged.

#### Scenario: E without a path
- **WHEN** the operator enters `E`
- **THEN** the monitor prints an error and the `*` prompt returns

### Requirement: The terminal is full screen while the editor is open
While the editor is open on a terminal, the session MUST read keys one at a time without waiting for Return and MUST repaint the 80×24 text page after each key. Leaving the editor MUST restore line input and the monitor's line output.

#### Scenario: A single key reaches the editor
- **GIVEN** the editor is open on a terminal
- **WHEN** the operator presses `j` without Return
- **THEN** the cursor moves down and the terminal shows the repainted page

#### Scenario: Line mode after quit
- **WHEN** the operator quits the editor with `:q`
- **THEN** the next monitor command is read as a full line ending in Return

### Requirement: Terminal arrow sequences become arrow keys
While the editor is open on a terminal, the sequences `ESC [ A`, `ESC [ B`, `ESC [ C`, and `ESC [ D` MUST reach the editor as one Up `$10`, Down `$0E`, Right `$15`, or Left `$08` key. A lone Escape MUST reach the editor as `$1B`, and Backspace (`$7F` or `$08` from the terminal) MUST reach it as `$7F`.

#### Scenario: Up arrow
- **WHEN** the terminal sends `ESC [ A` while the editor is open
- **THEN** the editor receives the single key `$10`

#### Scenario: Lone escape
- **WHEN** the terminal sends `ESC` with no following byte ready
- **THEN** the editor receives `$1B`

### Requirement: The monitor runs in the text window when one opens
With no files, when a text window opens the monitor session MUST read keys from the window and show its output on the window's 80×24 page, starting from a blank page in light gray on black. It MUST NOT write to the terminal. When no window opens, the session MUST stay on the terminal.

#### Scenario: Edit from the window
- **GIVEN** a text window opens for a session with no files
- **WHEN** the operator types `E t.asm`, changes the file, and enters `:wq`
- **THEN** the window showed the `*` prompt and the editor page
- **AND** the file holds the change and nothing was written to the terminal
