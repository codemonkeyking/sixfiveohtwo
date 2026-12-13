# asm-editor Specification

## Purpose

Lets the operator open, change, and save an assembly source file from inside the emulator with a small modal, vi-style editor that runs as 6502 code on the 80×24 text page.

## Requirements

### Requirement: The editor shows the file on the text page
Opening a file MUST show its lines from the first line on rows 0–22, one line per row, starting at column 0. Row 23 MUST be a status line that shows the path, the cursor's 1-based line number, and `[+]` when the buffer has unsaved changes. The cursor MUST start at line 1, column 0, in normal mode.

#### Scenario: Open a two-line file
- **GIVEN** a file `t.asm` holding `LDA #1\nRTS\n`
- **WHEN** the operator enters `E t.asm` at the monitor
- **THEN** row 0 shows `LDA #1` and row 1 shows `RTS`
- **AND** row 23 shows `t.asm` and line `1` without `[+]`

### Requirement: A missing file opens an empty buffer
When the path names no file, the editor MUST open an empty buffer for that path and the status line MUST mark it as new. Nothing MUST be created on disk until the buffer is written.

#### Scenario: Open a new file
- **WHEN** the operator enters `E new.asm` and `new.asm` does not exist
- **THEN** the editor shows an empty buffer with `new.asm [new]` on row 23
- **AND** no file `new.asm` exists yet

### Requirement: Files larger than the buffer are refused
A file larger than 32768 bytes MUST NOT open. The monitor MUST print an error naming the size and stay at its prompt with memory unchanged.

#### Scenario: Oversized file
- **WHEN** the operator enters `E big.asm` for a 40000-byte file
- **THEN** the monitor prints an error containing `40000`
- **AND** the `*` prompt returns

### Requirement: Normal mode moves the cursor
In normal mode `h`, `j`, `k`, `l` and the Left, Down, Up, Right key bytes MUST move the cursor one column or line. Movement MUST stop at the buffer and line edges, and a vertical move MUST clamp the column to the target line's length.

#### Scenario: Down onto a shorter line
- **GIVEN** line 1 is `LDA #1` with the cursor at column 5 and line 2 is `RTS`
- **WHEN** the operator presses `j`
- **THEN** the cursor is on line 2 at column 2

#### Scenario: Left at column 0 stays
- **WHEN** the cursor is at column 0 and the operator presses `h`
- **THEN** the cursor does not move

### Requirement: Normal mode jumps within a line
`0` MUST move the cursor to column 0 and `$` MUST move it to the last character of the line.

#### Scenario: End of line
- **GIVEN** the cursor is on `LDA #1` at column 0
- **WHEN** the operator presses `$`
- **THEN** the cursor is at column 5

### Requirement: Normal mode jumps between lines
`gg` MUST move to line 1, `G` MUST move to the last line, and the command `:N` MUST move to line N, clamped to the last line. Each jump MUST put the cursor at column 0.

#### Scenario: Go to line by number
- **GIVEN** a 50-line buffer
- **WHEN** the operator types `:30` and Return
- **THEN** the cursor is on line 30 at column 0

### Requirement: The view follows the cursor
When the cursor leaves rows 0–22 the view MUST scroll so the cursor line is visible. When the cursor column is past column 79 the view MUST shift horizontally so the cursor is visible; otherwise a line longer than 80 characters MUST be cut at column 79.

#### Scenario: Scroll down past the last row
- **GIVEN** a 50-line buffer with the cursor on line 23 and line 1 on row 0
- **WHEN** the operator presses `j`
- **THEN** row 0 shows line 2 and row 22 shows line 24

### Requirement: Bytes outside printable ASCII are shown, not changed
A byte outside `$20`–`$7E` in a line MUST appear as `.` and MUST be written back unchanged. A CR directly before LF MUST be dropped on open.

#### Scenario: CRLF file opens as plain lines
- **WHEN** the operator opens a file holding `NOP\r\nRTS\r\n`
- **THEN** row 0 shows `NOP` and row 1 shows `RTS`

### Requirement: Insert mode is entered from normal mode
`i` MUST insert before the cursor, `a` after it, `I` at column 0, `A` at the end of the line, `o` on a new line below, and `O` on a new line above. The status line MUST show `-- INSERT --` while in insert mode.

#### Scenario: Open a line below
- **GIVEN** a buffer `NOP\nRTS\n` with the cursor on line 1
- **WHEN** the operator presses `o`
- **THEN** line 2 is empty, `RTS` is line 3, and the cursor is on line 2 in insert mode

### Requirement: Insert mode edits text
In insert mode a printable key MUST insert at the cursor, Return MUST split the line at the cursor, and Backspace MUST delete the character left of the cursor, joining with the previous line at column 0. Escape MUST return to normal mode with the cursor one column left, not before column 0.

#### Scenario: Type then escape
- **GIVEN** an empty buffer
- **WHEN** the operator presses `i`, types `RTS`, then Escape
- **THEN** line 1 is `RTS`, the cursor is at column 2 in normal mode, and the status line shows `[+]`

#### Scenario: Backspace joins lines
- **GIVEN** the buffer `NOP\nRTS\n` in insert mode at line 2 column 0
- **WHEN** the operator presses Backspace
- **THEN** line 1 is `NOPRTS` and the cursor is at column 3

### Requirement: Normal mode deletes text
`x` MUST delete the character under the cursor. `dd` MUST delete the cursor line and copy it into the line register.

#### Scenario: Delete a line
- **GIVEN** the buffer `NOP\nRTS\n` with the cursor on line 1
- **WHEN** the operator presses `dd`
- **THEN** the buffer is `RTS\n`

### Requirement: Normal mode yanks and puts lines
`yy` MUST copy the cursor line into the line register. `p` MUST insert the register as a new line below the cursor line and `P` above it. `p` with an empty register MUST leave the buffer unchanged.

#### Scenario: Duplicate a line
- **GIVEN** the buffer `NOP\n` with the cursor on line 1
- **WHEN** the operator presses `yy` then `p`
- **THEN** the buffer is `NOP\nNOP\n` and the cursor is on line 2

### Requirement: A full buffer refuses inserts
An edit that would grow the buffer past 32768 bytes MUST leave the buffer unchanged and show `buffer full` on the status line.

#### Scenario: Insert into a full buffer
- **GIVEN** a buffer holding 32768 bytes in insert mode
- **WHEN** the operator types `A`
- **THEN** the buffer is unchanged and row 23 shows `buffer full`

### Requirement: The command line writes the buffer
`:w` MUST write the buffer to the current path with LF line ends, ending in LF, and clear `[+]`. `:w path` MUST write to that path and make it the current path. A failed write MUST show the host error on the status line and keep `[+]`.

#### Scenario: Write after an edit
- **GIVEN** `t.asm` holding `RTS\n` opened and changed to `NOP\nRTS`
- **WHEN** the operator types `:w` and Return
- **THEN** `t.asm` holds `NOP\nRTS\n` and the status line has no `[+]`

### Requirement: The command line leaves the editor
`:q` MUST return to the monitor when there are no unsaved changes, and otherwise MUST stay and show `unsaved changes`. `:q!` MUST return without writing. `:wq` MUST write, then return only if the write succeeded. Returning MUST clear the text page and show the monitor prompt.

#### Scenario: Quit refused with changes
- **GIVEN** a buffer with `[+]`
- **WHEN** the operator types `:q` and Return
- **THEN** the editor stays open and row 23 shows `unsaved changes`

#### Scenario: Force quit
- **GIVEN** a buffer with `[+]`
- **WHEN** the operator types `:q!` and Return
- **THEN** the `*` prompt returns and the file on disk is unchanged

### Requirement: Escape or an unknown command leaves the command line
Escape on the `:` line MUST return to normal mode without running anything. An unknown command MUST show `unknown command` on the status line and leave the buffer unchanged.

#### Scenario: Unknown command
- **WHEN** the operator types `:zz` and Return
- **THEN** row 23 shows `unknown command` and the buffer is unchanged

### Requirement: Editing leaves main RAM alone
Opening, editing, and leaving the editor MUST NOT change main memory `$0C00`–`$D7FF` or the operator's registers.

#### Scenario: Deposited program survives an edit
- **GIVEN** the operator deposited `A9 42 60` at `$0C00`
- **WHEN** the operator opens a file, edits it, and quits with `:q!`
- **THEN** `$0C00`–`$0C02` still hold `A9 42 60`
