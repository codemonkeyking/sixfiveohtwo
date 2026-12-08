# Tasks

## 1. Assembler

- [x] 1.1 Add `assemble(cpu, source)` with `* =` / `.org`. Verify `* = $0C00` then `LDA #$42` writes `$0C00=$A9`, `$0C01=$42`. Lint `assemble.js`.
- [x] 1.2 Reject unknown mnemonics without writing. Verify `ZZZ` at `$0C00` throws and `$0C00` stays `$00`.
- [x] 1.3 Resolve forward labels. Verify `BNE done` / `LDA #$00` / `done:` / `RTS` at `$0C00` then GO leaves A `$00`.
- [x] 1.4 Expand `.macro` / `.endmacro`. Verify `ldimm $42` emitting `LDA #val` writes `$A9 $42` at `$0C00`.

## 2. Kernal text

- [x] 2.1 Add `examples/kernal.asm` at `$F800` with CHROUT at `$FFD2`. Verify JSR `$FFD2` with A=`$41`, `$24=0`, `$25=0`, `$26=$70` writes `$0400=$41`, `$D800=$70`, `$24=$01`.
- [x] 2.2 Leave hardware vectors alone. Verify loading kernal keeps `$FFFA` as `$AA`.

## 3. Lorem in assembly

- [x] 3.1 Add `examples/lorem.asm` that fills the page via CHROUT (distinct palettes; per-glyph fg only if bg is 0). Verify the file contains Lorem and `JSR` to CHROUT.
- [x] 3.2 Change `examples/lorem.js` to assemble kernal + lorem, `initPalette`, GO `$0C00`, print `formatTextPage`. Verify last glyph cell is written and `$0B80` stays `$AA`.

## 4. Docs

- [x] 4.1 Add ADR 0025 for host assembler and `$F800` kernal vs monitor assembly. List it in `docs/adr/README.md` and `AGENTS.md`.
- [x] 4.2 Update `README.md` and `docs/memory-map.md` for `assemble.js`, `$F800`–`$FFEF`, and `examples/lorem.asm`. Verify the README does not claim the `*` prompt assembles source.

## 5. Integration

- [x] 5.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.

## Workflow follow-up

- Archive the change after review.
- Commit and push only when asked.
