# Tasks

## 1. Color nibbles and string write

- [x] 1.1 Add `packColor(fg, bg)` in `text.js`. Verify 14,1 yields `$E1`, and fg 16 throws.
- [x] 1.2 Add `writeString(cpu, row, col, text, fg, bg)` that packs color, validates fit, then writes with wrap at column 80. Verify `"AB"` at 0,79 with fg 7 bg 0 writes `$044F=$41`, `$D84F=$70`, `$0450=$42`; `"AB"` at 23,79 throws and `$0B7F` stays `$00`.
- [x] 1.3 Verify a last-cell write and a full-page Lorem fill leave `$0B80` and `$DF80` unchanged, and that `fillCells` of two cells at 23,79 throws.
- [x] 1.4 Split glyphs `$0400`–`$0B7F` and colors `$D800`–`$DF7F`. Verify home glyph `$0400`, home color `$D800`, last glyph `$0B7F`, last color `$DF7F`.

## 2. Display and example

- [x] 2.1 Add `display.js` with `formatTextPage(cpu)` returning 24 newline-joined lines, printable ASCII as-is, other glyphs `.`, RGB SGR from the `$E000` table. Verify `"Hi"` at 0,0 fg 7 bg 0 after `initPalette` uses `38;2;170;170;170` on black, has 24 lines, and leaves A `$00`. Lint `display.js`.
- [x] 2.3 Add `writePalette` / `initPalette` at `$E000`. Verify index 1 writes `$E004`–`$E007`, index 16 throws, and `$E040` is unchanged.
- [x] 2.2 Add `examples/lorem.js` that writes Lorem Ipsum until the 80×24 page is full, with a different palette per copy and per-glyph foregrounds only on black background, then prints `formatTextPage`. Verify the file contains Lorem and fills the last cell. Lint the example.

## 3. Record and README

- [x] 3.1 Add ADR 0022–0024. Mark 0021/0022 packing superseded. List 0024 in `docs/adr/README.md` and `AGENTS.md`.
- [x] 3.2 Update `README.md` layout to name `display.js` and `examples/lorem.js`. Verify it does not claim the REPL renders the screen.
- [x] 3.3 Add `docs/memory-map.md` with glyphs, color indices, and the `$E000` RGBA table. Link it from the README.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.
