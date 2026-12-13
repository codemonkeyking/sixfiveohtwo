# 61. COUT treats Return and Backspace as cursor moves

Date: 2026-12-12

## Status

Accepted

## Context

`$FDED` (COUT) jumped straight to CHROUT, which stores every byte as a glyph. The terminal session hides this, because the host traces each COUT byte to stdout and the terminal acts on `\n` and `\b`. In the text window (ADR 0059), the monitor's Return was drawn as a glyph and never started a new line. An error such as `invalid command: zz` ran on after the typed line, and the next `* ` prompt continued on the same row. Backspace also drew a glyph and left the deleted character on screen.

## Decision

- COUT at `$FDED` now handles two bytes itself. `$0D` moves to column 0 of the next row, scrolling the page when the cursor is on row 23. `$08` moves back one cell, or to column 79 of the row above at column 0, and stays put at row 0 column 0. Both keep A and write no glyph. Every other byte goes to CHROUT unchanged.
- CHROUT at `$FFD2` still stores any byte as a glyph, so programs that draw control-range glyphs keep working.
- When the monitor erases a character it echoes BS, space, BS, which clears the cell both on the text page and on a terminal.
- The window's Delete key and the terminal's `ESC [ 3 ~` send `$7F`, the same as Backspace.

## Consequences

- Monitor output, error lines, and the editor's open-error message start on new lines in the window, as they already did in a terminal.
- `KCOUT` in `include/kernal.asm` is no longer the same as `KCHROUT`. Programs that sent `$0D` or `$08` through `$FDED` to draw a glyph now get a cursor move.
- The kernal uses 56 more bytes of the gap below RDKEY at `$FD0C`, which leaves 55.
- In the editor, the Delete key acts as Backspace (in insert mode it deletes to the left of the cursor), not as vi's forward delete.
