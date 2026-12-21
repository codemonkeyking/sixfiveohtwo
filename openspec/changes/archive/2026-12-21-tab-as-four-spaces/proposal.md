# Proposal

## Why

The tab character (`$09`) has no special handling in COUT or the shell line editor. COUT writes it as a glyph (the character at code point 9), and the shell's `getline` silently drops it because it filters out bytes below `$20`. Programs that output tabs—including `cat` and `more` displaying files with tab bytes—produce garbled output instead of aligned columns.

## What Changes

- **COUT** (`$FDED`): recognize `$09` alongside `$0D` and `$08`. Expand it to 1–4 spaces, advancing the cursor to the next column that is a multiple of 4. The tab byte is not written as a glyph, and A is kept, matching the Return and Backspace contract.
- **Shell line editor** (`getline`): when the user presses Tab, insert 1–4 space bytes into the line buffer (up to the next multiple-of-4 column) and echo them, instead of silently dropping the key.

No change to vi: it already expands Tab to spaces in insert mode (spec `asm-editor`, requirement "Insert mode edits text").

## Capabilities

### New Capabilities

(none)

### Modified Capabilities

- `kernal-text`: add a requirement for COUT to expand `$09` to spaces at 4-column tab stops.
- `os-shell`: add a requirement for `getline` to expand Tab into spaces in the input buffer.

## Impact

- **ROM code**: `rom/kernal.asm` (COUT) gains a tab branch (~15 bytes). `rom/shell.asm` (`getline`) gains a tab branch (~20 bytes).
- **Kernal include**: `include/kernal.asm` does not change; no new entry point.
- **Tests**: new Go unit tests for COUT tab expansion. New Godog scenario for the shell line editor.
- **Existing programs**: any 6502 program that sends `$09` to COUT will now see spaces instead of a glyph. Programs that relied on the glyph at code point 9 (unlikely) would need to use CHROUT directly.
- **Standard I/O**: when output is redirected, COUT writes the tab byte (`$09`) to the file as-is (the expansion is screen-side only); this matches how Return is written as LF to a file.
