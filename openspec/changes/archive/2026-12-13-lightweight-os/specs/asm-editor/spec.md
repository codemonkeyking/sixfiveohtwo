## MODIFIED Requirements

### Requirement: The editor shows the file on the text page
The editor MUST be the `/bin` program `vi` (`examples/bin/vi.asm`), started from the OS shell as `vi path`, with `path` resolved like any shell path. Opening a file MUST show its lines from the first line on rows 0–22, one line per row, starting at column 0. Row 23 MUST be a status line that shows the path, the cursor's 1-based line number, and `[+]` when the buffer has unsaved changes. The cursor MUST start at line 1, column 0, in normal mode.

#### Scenario: Open a two-line file
- **GIVEN** a file `t.asm` holding `LDA #1\nRTS\n` in the shell's current directory
- **WHEN** the operator enters `vi t.asm` at the shell
- **THEN** row 0 shows `LDA #1` and row 1 shows `RTS`
- **AND** row 23 shows `t.asm` and line `1` without `[+]`

### Requirement: A missing file opens an empty buffer
When the path names no file, the editor MUST open an empty buffer for that path and the status line MUST mark it as new. Nothing MUST be created on disk until the buffer is written.

#### Scenario: Open a new file
- **WHEN** the operator enters `vi new.asm` and `new.asm` does not exist
- **THEN** the editor shows an empty buffer with `new.asm [new]` on row 23
- **AND** no file `new.asm` exists yet

### Requirement: Files larger than the buffer are refused
A file larger than 32768 bytes MUST NOT open. `vi` MUST print an error naming the size and return to the shell prompt.

#### Scenario: Oversized file
- **WHEN** the operator enters `vi big.asm` for a 40000-byte file
- **THEN** the screen shows an error containing `40000`
- **AND** the shell prompt returns

### Requirement: The command line writes the buffer
`:w` MUST write the buffer through the OS `open`/`write`/`close` syscalls to the current path with LF line ends, ending in LF, and clear `[+]`. `:w path` MUST write to that path and make it the current path. A failed write MUST show the error on the status line and keep `[+]`.

#### Scenario: Write after an edit
- **GIVEN** `t.asm` holding `RTS\n` opened and changed to `NOP\nRTS`
- **WHEN** the operator types `:w` and Return
- **THEN** `t.asm` holds `NOP\nRTS\n` and the status line has no `[+]`

### Requirement: The command line leaves the editor
`:q` MUST return to the shell when there are no unsaved changes, and otherwise MUST stay and show `unsaved changes`. `:q!` MUST return without writing. `:wq` MUST write, then return only if the write succeeded. Returning MUST clear the text page and show the shell prompt.

#### Scenario: Quit refused with changes
- **GIVEN** a buffer with `[+]`
- **WHEN** the operator types `:q` and Return
- **THEN** the editor stays open and row 23 shows `unsaved changes`

#### Scenario: Force quit
- **GIVEN** a buffer with `[+]`
- **WHEN** the operator types `:q!` and Return
- **THEN** the shell prompt returns and the file on disk is unchanged

### Requirement: Editing leaves main RAM alone
Opening, editing, and leaving the editor MUST NOT change main memory `$2000`–`$9FFF` (data RAM under the aux window). The buffer MUST live in aux memory through the RAMRD/RAMWRT window.

#### Scenario: Deposited program survives an edit
- **GIVEN** main memory `$3000`–`$3002` holds `A9 42 60`
- **WHEN** the operator opens a file with `vi`, edits it, and quits with `:q!`
- **THEN** `$3000`–`$3002` still hold `A9 42 60`
