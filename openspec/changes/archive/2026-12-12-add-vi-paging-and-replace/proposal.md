# Proposal

## Why

The resident editor moves only by one line or one column, plus `gg`, `G`, and `:N`. That makes a long `.asm` file slow to get around. Editing can only insert text, so fixing an operand means deleting it and typing it again. After saving, running the file still means leaving the emulator, because the monitor cannot assemble a file. In the text window, monitor output also ran together on one row, because COUT drew Return and Backspace as glyphs.

## What Changes

- Page forward and back with `Ctrl-F` / `Ctrl-B` and the PageDown / PageUp keys. Each moves one screen (23 rows) less two lines of overlap.
- `:$` jumps to the last line. `:N` and `G` are already there and stay unchanged.
- Word motions `w` and `b`, and screen motions `H` / `L` (top / bottom row of the view).
- Replace (overwrite) mode: `R` enters it, the status line shows `-- REPLACE --`, and typed characters overwrite the text under the cursor. Past the end of the line they append.
- `r` followed by a character replaces the one character under the cursor without leaving normal mode.
- The Insert key switches between `-- INSERT --` and `-- REPLACE --` while editing, as in vim.
- New key bytes reach RDKEY: `Ctrl-F` `$06`, `Ctrl-B` `$02`, PageDown `$06`, PageUp `$02`, Insert `$0F`. These come from the text window, and in a terminal from `ESC [ 6 ~`, `ESC [ 5 ~`, and `ESC [ 2 ~`.
- Monitor `A path` assembles an `.asm` file into memory and prints its origin. `RUN path` assembles it and runs it like `go65 file.asm`: keys reach RDKEY, the page is painted, it runs at `-hz`, and it returns to `*` in text mode.
- COUT (`$FDED`) moves the cursor on Return (`$0D`) and Backspace (`$08`) instead of drawing them. CHROUT (`$FFD2`) is unchanged. Monitor Backspace erases the character with BS, space, BS. The window's Delete key and the terminal's `ESC [ 3 ~` send `$7F`.
- No mode is added for "edit vs normal": the editor is already modal. Normal mode runs commands, insert and replace modes edit text, and `:` runs line commands.

## Capabilities

### New Capabilities
<!-- none -->

### Modified Capabilities
- `asm-editor`: adds paging, `:$`, word and screen motions, replace mode, `r`, and the Insert toggle.
- `hex-monitor`: adds `A path` and `RUN path`, one line per command in the window, Backspace that erases, and the Delete key.
- `kernal-text`: COUT treats Return and Backspace as cursor moves.

## Impact

- `rom/editor.asm`: new key table rows, the page, word, and replace handlers, the `:$` parse, and the `-- REPLACE --` string. This must fit the about 786 bytes left below `$F000` (the image now ends at `$ECEE`).
- `internal/display/window/window.go`: `KeyByte` maps PageUp, PageDown, and Insert. Shortcuts deliver `Ctrl-F` and `Ctrl-B`.
- `internal/monitor/editor.go`: `TranslateKeys` turns `ESC [ 2|5|6 ~` into key bytes and exports the new key constants.
- Tests in `internal/monitor/editor_test.go` and `features/asm-editor.feature`. A new ADR 0060 records the added key bytes and replace mode, and amends the key-byte list in ADR 0059.
- `rom/kernal.asm` (COUT at `$FDED`), `include/kernal.asm`, `rom/monitor.asm` (Backspace echo and the `A`/`RUN` parse, within 135 free bytes below `$F7F0`), `internal/monitor` (host requests 11 and 12 and the RUN runner), `cmd/go65` (clock and display hooks for RUN), and the README monitor table. ADR 0061 records the COUT change and ADR 0062 records `A` and `RUN`.
