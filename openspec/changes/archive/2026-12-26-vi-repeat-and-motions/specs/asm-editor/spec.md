# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
