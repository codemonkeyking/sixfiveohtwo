# asm-editor Specification

## Purpose

Lets the operator open, change, and save an assembly source file from inside the emulator with a small modal, vi-style editor that runs as 6502 code on the 80×24 text page.

## Requirements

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
`gg` MUST move to line 1, `G` MUST move to the last line, the command `:N` MUST move to line N, clamped to the last line, and the command `:$` MUST move to the last line. Each jump MUST put the cursor at column 0.

#### Scenario: Go to line by number
- **GIVEN** a 50-line buffer
- **WHEN** the operator types `:30` and Return
- **THEN** the cursor is on line 30 at column 0

#### Scenario: Go to the last line from the command line
- **GIVEN** a 50-line buffer with the cursor on line 1
- **WHEN** the operator types `:$` and Return
- **THEN** the cursor is on line 50 at column 0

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

### Requirement: Normal mode deletes text
`x` MUST delete the character under the cursor. `dd` MUST delete the cursor line and copy it into the register as lines. With a count N, `Nx` MUST delete N characters, stopping at the end of the line, and `Ndd` MUST delete N lines, or as many as remain.

#### Scenario: Delete a line
- **GIVEN** the buffer `NOP\nRTS\n` with the cursor on line 1
- **WHEN** the operator presses `dd`
- **THEN** the buffer is `RTS\n`

#### Scenario: Delete two lines
- **GIVEN** the buffer `A\nB\nC\n` with the cursor on line 1
- **WHEN** the operator presses `2dd` then `p`
- **THEN** the buffer is `C\nA\nB\n`

### Requirement: Normal mode yanks and puts lines
`yy` and `Y` MUST copy the cursor line into the register as lines, and `Nyy` or `NY` MUST copy N lines, or as many as remain. `p` MUST insert register lines below the cursor line and `P` above it, leaving the cursor at column 0 of the first put line. `p` with an empty register MUST leave the buffer unchanged. The register MUST keep at most 255 bytes.

#### Scenario: Duplicate a line
- **GIVEN** the buffer `NOP\n` with the cursor on line 1
- **WHEN** the operator presses `yy` then `p`
- **THEN** the buffer is `NOP\nNOP\n` and the cursor is on line 2

#### Scenario: Yank two lines and put them above
- **GIVEN** the buffer `A\nB\nC\nD\n` with the cursor on line 2
- **WHEN** the operator presses `2Y`, `G`, then `P`
- **THEN** the buffer is `A\nB\nC\nB\nC\nD\n` and the cursor is on line 4

### Requirement: A full buffer refuses inserts
An edit that would grow the buffer past 32768 bytes MUST leave the buffer unchanged and show `buffer full` on the status line.

#### Scenario: Insert into a full buffer
- **GIVEN** a buffer holding 32768 bytes in insert mode
- **WHEN** the operator types `A`
- **THEN** the buffer is unchanged and row 23 shows `buffer full`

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

### Requirement: Escape or an unknown command leaves the command line
Escape on the `:` line MUST return to normal mode without running anything. An unknown command MUST show `unknown command` on the status line and leave the buffer unchanged.

#### Scenario: Unknown command
- **WHEN** the operator types `:zz` and Return
- **THEN** row 23 shows `unknown command` and the buffer is unchanged

### Requirement: Editing leaves main RAM alone
Opening, editing, and leaving the editor MUST NOT change main memory `$2000`–`$9FFF` or hires page 1 (bank 2). The buffer MUST live in bank 3 (hires page 2) through the RAMRD/RAMWRT window, and the editor MUST draw the screen through the text bank.

#### Scenario: Deposited program survives an edit
- **GIVEN** main memory `$3000`–`$3002` holds `A9 42 60`
- **AND** bank 2 offset 0 is `$5A`
- **WHEN** the operator opens a file with `vi`, edits it, and quits with `:q!`
- **THEN** `$3000`–`$3002` still hold `A9 42 60`
- **AND** bank 2 offset 0 is still `$5A`

### Requirement: Normal mode yanks characters
`yw` MUST copy from the cursor to where `w` would move, and `Nyw` to where `w` would move after N repeats. `y$` MUST copy from the cursor to the end of the line. Neither MUST copy past the end of the line or move the cursor. After a character yank, `p` MUST insert the text after the cursor character and `P` before it, leaving the cursor on the last inserted character.

#### Scenario: Yank a word and put it
- **GIVEN** the line `LDA #1` with the cursor at column 0
- **WHEN** the operator presses `yw`, `$`, then `p`
- **THEN** the line is `LDA #1LDA ` and the cursor is at column 9

#### Scenario: Yank to the end of the line
- **GIVEN** the line `STA $0400` with the cursor at column 4
- **WHEN** the operator presses `y$`, `0`, then `P`
- **THEN** the line is `$0400STA $0400`

### Requirement: A count repeats or extends a normal-mode command
Digits typed in normal mode MUST build a count, where `0` counts only after another digit. The count MUST repeat `h`, `j`, `k`, `l`, the arrow keys, `w`, `b`, `e`, `x`, `p`, `P`, `n` and `N`. It MUST set the number of lines for `yy`, `Y`, `dd` and `cc`, and the number of the character for `f` and `t`. After `d`, `c` or `y` a count MUST count the motion; with one before the operator too, the two MUST be multiplied. `NG` and `Ngg` MUST move to line N. Any other key MUST clear the count.

#### Scenario: Count a motion
- **GIVEN** a 50-line buffer with the cursor on line 1
- **WHEN** the operator presses `10j`
- **THEN** the cursor is on line 11

#### Scenario: Go to a line with a count
- **GIVEN** a 50-line buffer
- **WHEN** the operator presses `25G`
- **THEN** the cursor is on line 25 at column 0

### Requirement: Normal mode pages through the buffer
`Ctrl-F` (`$06`) MUST move the view forward 21 lines (one screen less two lines of overlap) and put the cursor on the top row. `Ctrl-B` (`$02`) MUST move the view back 21 lines, not before line 1, and put the cursor on the bottom row. Each page move MUST put the cursor at column 0 and stop at the first or last line.

#### Scenario: Page forward
- **GIVEN** a 100-line buffer with line 1 on row 0 and the cursor on line 1
- **WHEN** the operator presses `Ctrl-F`
- **THEN** row 0 shows line 22 and the cursor is on line 22 at column 0

#### Scenario: Page back
- **GIVEN** a 100-line buffer with line 22 on row 0 and the cursor on line 22
- **WHEN** the operator presses `Ctrl-B`
- **THEN** row 0 shows line 1 and the cursor is on line 23 at column 0

#### Scenario: Page forward near the end
- **GIVEN** a 30-line buffer with line 1 on row 0
- **WHEN** the operator presses `Ctrl-F` twice
- **THEN** the cursor is on line 30

### Requirement: Normal mode moves by word
`w` MUST move to the start of the next word and `b` MUST move to the start of the current or previous word. A word is a run of letters, digits, and `_`, or a run of other non-blank characters. Both motions MUST cross line ends, and they MUST stop at the start or end of the buffer.

#### Scenario: Word forward over punctuation
- **GIVEN** the line `LDA #$20` with the cursor at column 0
- **WHEN** the operator presses `w` twice
- **THEN** the cursor is at column 6

#### Scenario: Word forward to the next line
- **GIVEN** the buffer `NOP\nRTS\n` with the cursor at line 1 column 0
- **WHEN** the operator presses `w`
- **THEN** the cursor is on line 2 at column 0

#### Scenario: Word back
- **GIVEN** the line `STA $0400` with the cursor at column 6
- **WHEN** the operator presses `b`
- **THEN** the cursor is at column 5

### Requirement: Normal mode jumps within the view
`H` MUST move the cursor to the line on row 0 and `L` MUST move it to the last line shown on rows 0–22, each at column 0. The view MUST NOT scroll.

#### Scenario: Bottom of the view
- **GIVEN** a 50-line buffer with line 1 on row 0 and the cursor on line 1
- **WHEN** the operator presses `L`
- **THEN** the cursor is on line 23 and row 0 still shows line 1

### Requirement: Replace mode overwrites text
`R` MUST enter replace mode and the status line MUST show `-- REPLACE --`. In replace mode a printable key MUST overwrite the character under the cursor and move right. At the end of the line it MUST insert instead. Return MUST split the line as in insert mode. Backspace MUST move the cursor left one column, not before column 0, without changing the text. Escape MUST return to normal mode with the cursor one column left, not before column 0. Any change MUST mark the buffer `[+]`.

#### Scenario: Overwrite an operand
- **GIVEN** the line `LDA #1` with the cursor at column 5
- **WHEN** the operator presses `R`, types `42`, then Escape
- **THEN** the line is `LDA #42` and the cursor is at column 6 in normal mode

#### Scenario: Overwrite in the middle of a line
- **GIVEN** the line `LDA #1` with the cursor at column 0
- **WHEN** the operator presses `R`, types `ST`, then Escape
- **THEN** the line is `STA #1`

### Requirement: Normal mode replaces one character
`r` followed by a printable key MUST replace the character under the cursor and stay in normal mode with the cursor unmoved. On an empty line, or when the second key is Escape or not printable, `r` MUST leave the buffer unchanged.

#### Scenario: Replace one character
- **GIVEN** the line `LDX #1` with the cursor at column 2
- **WHEN** the operator presses `r` then `Y`
- **THEN** the line is `LDY #1`, the cursor is at column 2, and the editor is in normal mode

### Requirement: The Insert key switches the editing mode
The Insert key (`$0F`) MUST switch insert mode to replace mode and replace mode to insert mode, and the status line MUST follow. In normal mode it MUST enter insert mode as `i` does.

#### Scenario: Toggle to replace while typing
- **GIVEN** the line `ABC` in insert mode with the cursor at column 0
- **WHEN** the operator presses Insert and types `X`
- **THEN** the line is `XBC` and row 23 shows `-- REPLACE --`

### Requirement: Paging and editing keys reach the editor
The text window MUST send `$06` for `Ctrl-F` and PageDown, `$02` for `Ctrl-B` and PageUp, and `$0F` for Insert. A terminal sequence `ESC [ 6 ~`, `ESC [ 5 ~`, or `ESC [ 2 ~` that arrives in one read MUST become `$06`, `$02`, or `$0F`. Raw `Ctrl-F` and `Ctrl-B` bytes from a terminal MUST pass through unchanged.

#### Scenario: Terminal PageDown
- **WHEN** a terminal sends `ESC [ 6 ~` in one read
- **THEN** the editor receives the single key `$06`

### Requirement: Search finds text
`/text` and Return MUST move the cursor to the next place after it that holds `text`, and `?text` to the one before it, going on at the other end of the buffer. `n` MUST search again in the same direction and `N` in the other, also with a count. Text MUST match exactly, within one line. With no match the cursor MUST stay and the status row MUST show `not found`. An empty text MUST stand for the last one.

#### Scenario: Forward and around
- **GIVEN** the buffer `ab`, `cab`, `x` with the cursor on the first `a`
- **WHEN** the operator types `/ab`, Return, then `n`
- **THEN** the cursor goes to line 2 column 1, and then to line 1 column 0

#### Scenario: No match
- **WHEN** the operator types `/zz` and Return, and the buffer has no `zz`
- **THEN** the cursor does not move and the status row shows `not found`

### Requirement: Substitution replaces text
`:s/old/new/` MUST replace the first `old` in the cursor's line and `:%s/old/new/` the first in every line; with `g` after the last `/`, every one. Any other punctuation after the `s` MUST serve in place of `/`, and the last one MAY be left out. The cursor MUST go to the start of the last changed line. With no match the status row MUST show `not found`. If the result does not fit the buffer, nothing MUST change and the row MUST show `buffer full`.

#### Scenario: Every line
- **GIVEN** the buffer `aa`, `b`, `a`
- **WHEN** the operator types `:%s/a/xy/g` and Return
- **THEN** the buffer is `xyxy`, `b`, `xy` and the cursor is on line 3

#### Scenario: The first in the line
- **GIVEN** the buffer `aa`
- **WHEN** the operator types `:s/a/b` and Return
- **THEN** the buffer is `ba`

### Requirement: Undo takes back the last change
`u` in normal mode MUST put the text and the cursor back to before the last change, where one command, its count, or everything typed until Escape is one change. `u` again MUST bring the change back. With no change yet the status row MUST show `nothing to undo`. A command that changes nothing MUST NOT be a change.

#### Scenario: Undo and redo
- **GIVEN** the buffer `one`, `two`
- **WHEN** the operator types `dd`, `u`, `u`
- **THEN** the buffer is `two`, then `one` and `two`, then `two`

#### Scenario: Typed text
- **WHEN** the operator types `ihello`, Return, `x`, Escape, `u`
- **THEN** the buffer is as it was before `i`

### Requirement: Deletes and changes by part
`dw` MUST delete what `yw` copies, and `d$` and `D` to the end of the line. `cw` MUST do so but keep the blanks after the word, `c$` and `C` to the end of the line, and `cc` MUST empty the line; these MUST go on in insert mode. All MUST put what they delete in the register. A count MUST work for `dw`, `cw` and `cc`.

#### Scenario: Change a word
- **GIVEN** the buffer `one two` with the cursor on `o`
- **WHEN** the operator types `cwsix`, Escape
- **THEN** the buffer is `six two`

### Requirement: J joins lines
`J` MUST join the next line to the cursor's, with one space in place of the line end and the blanks that follow it, but none after a blank or before an empty rest. With a count, that many lines MUST become one. On the last line it MUST do nothing.

#### Scenario: Indented line
- **GIVEN** the buffer `if x` and `    y`
- **WHEN** the operator types `J`
- **THEN** the buffer is `if x y` and the cursor is on the space after `x`

### Requirement: Operators take any motion
`d`, `c` and `y` followed by a motion MUST delete, change or copy the text between the cursor and where the motion leads, and put it in the register. A motion that finds nothing, and any other key, MUST cancel the operator.

#### Scenario: Delete to the end of the file
- **GIVEN** the buffer `a`, `b`, `c` with the cursor on `b`
- **WHEN** the operator types `dG`
- **THEN** the buffer is `a`

#### Scenario: Change up to a character
- **GIVEN** the line `LDA (PTR),Y` with the cursor on `P`
- **WHEN** the operator types `ct)SRC`, Escape
- **THEN** the line is `LDA (SRC),Y`

#### Scenario: Nothing found
- **GIVEN** the line `abc`
- **WHEN** the operator types `cfx`
- **THEN** the buffer is unchanged, the mode is normal and the status row shows `not found`

### Requirement: What a motion covers
`h`, `l`, `w`, `b`, `0`, `$`, `/`, `?`, `n` and `N` MUST leave out the character they lead to; `e`, `f`, `t` and `%` MUST take it. `j`, `k`, `G`, `gg`, `H` and `L` MUST take whole lines.

#### Scenario: A bracket is taken
- **GIVEN** the line `f(a) b` with the cursor on `(`
- **WHEN** the operator types `d%`
- **THEN** the line is `f b`

### Requirement: The cursor after a copy
After `y` the cursor MUST be at the start of the text, or stay in its column at the first of the lines.

#### Scenario: Copy the line above too
- **GIVEN** the buffer `bb`, `cc` with the cursor on the second `c`
- **WHEN** the operator types `yk`
- **THEN** the cursor is on the second `b` and the register has both lines

### Requirement: More motions within text
`e` MUST move to the end of the word, or of the next one when it is there already. `f` and a character MUST move to the next such character of the line, and `t` to the one before it; without one the cursor MUST stay and the status row MUST show `not found`. `%` MUST move from the first of `( ) [ ] { }` at or after the cursor in the line to the one that matches it, over nested ones.

#### Scenario: A nested bracket
- **GIVEN** the line `f((a)+b)` with the cursor on `f`
- **WHEN** the operator types `%`
- **THEN** the cursor is on the last `)`

### Requirement: The dot repeats the last change
`.` MUST do the last command that changed the text again at the cursor, with its count, motion and typed text. A count before `.` MUST replace that of the command. `u`, commands that change nothing and the `:` line MUST NOT count as the last change. With no change, or one of more than 254 keys, the status row MUST show `nothing to repeat`. `u` MUST take back a whole repeat.

#### Scenario: Repeat a changed word
- **GIVEN** the buffer `one one`
- **WHEN** the operator types `cwtwo`, Escape, `w`, `.`
- **THEN** the buffer is `two two`

#### Scenario: Repeat with a count
- **GIVEN** six lines
- **WHEN** the operator types `dd`, `3.`
- **THEN** two lines are left

### Requirement: The mouse places the cursor and scrolls
In a window a click with the left button MUST move the cursor of `vi` to the character there, or to the end of its line or the last line when there is none, in every mode. A click on the status row MUST do nothing. The wheel MUST move the view by the rows that it turned, up to the first and the last line, and the cursor only when its line would leave the view; it then keeps its column. In the middle of a command the mouse MUST end that command and change no text.

#### Scenario: Click
- **WHEN** the operator clicks column 2 of row 4 in a file of 40 lines
- **THEN** the cursor is on line 5, column 3

#### Scenario: Scroll past the cursor
- **GIVEN** the cursor is on line 1
- **WHEN** the wheel turns down by 5 rows
- **THEN** the first line on the screen is 6 and the cursor is on it
