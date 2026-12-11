# Tasks

## 1. Life board and panel

- [x] 1.1 Narrow `examples/life.asm` step/count to columns 0–49 (`CPY #50` / `CPY #49`, stride still 80) and blit 50 bytes per row. Verify the source no longer uses `CPY #80` / `CPY #79` in the inner loops.
- [x] 1.2 After CLS, paint `|` in column 50 on all 24 rows and copy a 24×26 `.text` panel (title, blank, ConwayLife.com wrap from design.md) into columns 51–76. Verify the source contains `|`, `Conway's Game of Life`, `underpopulation`, `overpopulation`, and 26-character padded lines.
- [x] 1.3 Fill leftover panel rows with a wrap of live-cell health color (dim green to bright yellow). Verify the source contains `dim green` and `bright yellow`.

## 2. Docs

- [x] 2.1 Update the README Life row and the `docs/kernal.md` Life sentence to the 50×24 board and rules panel. Verify both mention 50 columns and the panel.

## 3. Integration

- [x] 3.1 Run `make test`, `make lint`, and `make bdd` and verify they pass.
