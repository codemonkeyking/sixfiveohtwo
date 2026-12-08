# Tasks

## 1. Text page helpers

- [x] 1.1 Add `text.js` with `TEXT_BASE` `$0400`, 80 columns, 24 rows, and `cellAddress(row, col)`. Verify row 0 col 0 is `$0400` and row 23 col 79 is `$12FE`.
- [x] 1.2 Add `writeCell(cpu, row, col, glyph, color)` that stores glyph then color. Verify `$41`/`$07` at 0,0 writes `$0400`/`$0401`, and row 24 throws leaving `$0400` `$00`.
- [x] 1.3 Add `copyRows(cpu, srcRow, destRow, count)` using `memory.copyWithin` after bounds checks. Verify a cell at 0,0 copies to `$04A0`/`$04A1`, and copying row 1 onto row 0 keeps glyph `$42`.
- [x] 1.4 Add `fillCells(cpu, row, col, count, glyph, color)`. Verify two cells from 0,0 with `$20`/`$00` write `$0400` and `$0402`. Include `text.js` in `npm run lint`.

## 2. Record and README

- [x] 2.1 Add ADR 0021 for packed linear cells at `$0400`–`$12FF` versus Apple interleaved 80-col and C64 split color RAM. List it in `docs/adr/README.md` and `AGENTS.md`. Verify it states no LORES/HIRES and that text-aware programs load at `$1300`.
- [x] 2.2 Update `README.md` layout to name `text.js` and `$0400`–`$12FF`. Verify a reader sees both without a renderer claim.

## 3. Integration

- [x] 3.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.
