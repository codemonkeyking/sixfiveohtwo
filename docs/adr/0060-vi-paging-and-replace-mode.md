# 60. Paging, word motions, replace mode, yanks, and counts in the resident editor

Date: 2026-12-12

## Status

Accepted

## Context

The editor from ADR 0059 moves one line or one column at a time, plus `gg`, `G`, and `:N`. Getting around a long file is slow, and editing can only insert. RDKEY sees only the 7-bit bytes listed in ADR 0059. The text window dropped every key outside printable ASCII except those, and the terminal folded only `ESC [ A`–`D`. About 786 bytes were left below `$F000`.

## Decision

- Normal mode adds `Ctrl-F` and `Ctrl-B`, which page 21 lines (23 rows less two lines of overlap). `Ctrl-F` puts the cursor on the new top row and `Ctrl-B` on the new bottom row. `Ctrl-F` stops at the last line without scrolling, and `Ctrl-B` with line 1 already on row 0 goes to line 1. `H` and `L` go to the top and bottom rows of the view. `w` and `b` move by vi words (runs of `[A-Za-z0-9_]` or of other non-blank characters) and cross line ends. `:$` goes to the last line.
- `R` enters replace mode (`MODE` 2, status `-- REPLACE --`). A printable key overwrites the character under the cursor, or appends at the end of the line. Return splits the line. Backspace only moves left. `r` followed by a printable key replaces one character.
- A new key byte `$0F` (Insert) swaps insert and replace while editing, and acts as `i` in normal mode.
- More key bytes: `$06` page forward (`Ctrl-F`, PageDown) and `$02` page back (`Ctrl-B`, PageUp). The window maps PageDown, PageUp, and Insert in `KeyByte` and sends Ctrl+F and Ctrl+B through shortcuts. The terminal folds `ESC [ 6 ~`, `ESC [ 5 ~`, and `ESC [ 2 ~` only when all four bytes arrived in one read, the same rule as the arrows. Raw `$06` and `$02` from a terminal pass through.
- A `goto_line` routine moves from the cursor line rather than rewinding to the top, and `:N`, paging, `H`, `L`, `NG`, and `Ngg` all use it.
- The register has a kind: `YSET` 1 holds lines (joined by LF), 2 holds characters. `Y` is `yy`. `yw` and `y$` yank characters up to the line end without moving the cursor, and a character yank that copies nothing empties the register. A linewise `p`/`P` leaves the cursor at the start of the first put line. A character `p` inserts after the cursor character, `P` before it, and the cursor lands on the last inserted character.
- Digits build a 16-bit count (`0` only after another digit) through a `mul10` routine shared with `:N`. The first `NREP` entries of the key table (`h` `j` `k` `l`, the arrows, `w`, `b`, `x`, `p`, `P`) repeat up to 255 times. `yy`, `Y`, and `dd` take the count as lines and `yw` as words. A pending first key keeps the count. Any other key, and opening `:`, clears it.

## Consequences

- `Ctrl-U` and `Ctrl-D` are not offered, because `$15` is already the Right arrow (ADR 0059).
- The register still keeps at most 255 bytes, so a large `Nyy` or `Ndd` keeps only the first 255 bytes, although `dd` deletes every line. Counts after an operator (`y3y`) are not parsed. New zero page: `COUNT` `$8A`/`$8B`, `REPT` `$8C`, `LCOUNT` `$8D`.
- Backspace in replace mode does not restore what was overwritten, unlike vim.
- The image now ends at `$EFA4`, which leaves 91 bytes below the monitor. Undo and search do not fit.
