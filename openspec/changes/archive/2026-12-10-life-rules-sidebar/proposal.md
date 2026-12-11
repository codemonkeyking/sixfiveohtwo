# Proposal

## Why

`examples/life.asm` fills the whole 80×24 text page with Life, so a viewer never sees the B3/S23 rules. The 80-column page has room for a 50-wide board plus a static rules panel drawn from ConwayLife.com.

## What Changes

- Limit Life to a **50×23** board in columns 0–49, rows 1–23 (row 0 is the exit banner).
- Draw a `|` splitter at column 50 on every row.
- Draw a **26×24** panel in columns 52–77 (space after `|` at column 50): title `Conway's Game of Life` on row 0, a blank row, then a word-wrapped summary of the four ConwayLife.com rules, then a health-color legend. Panel text uses packed `$80` (bright green). Columns 78–79 stay unused.
- Keep B3/S23, live `O`, health in the foreground nibble, Gosper glider gun, dead off-board edges, BRK/`$27`, and `make life`. The gun still fits in 50 columns.

## Capabilities

### New Capabilities

- None.

### Modified Capabilities

- `game-of-life`: Board size 50×23 (rows 1–23); splitter and rules panel; edges remain dead (the `|`, panel, and row 0 are not neighbors).
- `text-display`: Life example paints the split page, not a full-width board.
- `project-readme`: README names the 50-column board and rules panel.

## Impact

`examples/life.asm` (step, blit, neighbor bounds, one-time panel paint). Godog `features/` Life scenarios if they assume 80-wide cells. README/kernal mentions of Life size if any. No CPU, kernal, or window API change.
