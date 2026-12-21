# Proposal

## Why

The Tab key does nothing in `vi` insert mode (keys below `$20` are ignored), so indenting means typing spaces by hand.

## What Changes

- In insert mode, Tab inserts spaces up to the next column that is a multiple of 4 (1 to 4 spaces). Tab stops are 4, not 8, to suit the 80-column display.
- The Fyne window sends Tab as `$09` (the terminal host already passes it through).
- Existing TAB bytes in a file are unchanged: they still show as `.` and are written back as is.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `asm-editor`: Tab in insert mode.

## Impact

- `examples/bin/vi.asm`: `ins_key` handles `$09`.
- `internal/display/window/window.go`: `KeyByte` maps `fyne.KeyTab`.
- Tests: window `KeyByte` unit test; vi feature scenarios.
- Docs: `docs/deck/slides/vi.html` (Edit card), republish the deck.
