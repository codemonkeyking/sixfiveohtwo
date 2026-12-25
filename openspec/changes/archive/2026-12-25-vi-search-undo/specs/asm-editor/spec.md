# Spec Delta

## ADDED Requirements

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
