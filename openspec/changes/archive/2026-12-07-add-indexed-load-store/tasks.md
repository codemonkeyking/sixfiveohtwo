# Tasks

## 1. Address helpers and zero-page indexed

- [x] 1.1 Add `zeroPageIndexed`, `absoluteIndexed`, and `readWordZeroPage` in `cpu/helpers.js`. Verify unit tests cover `$FF+$01` wrapping to `$00`, abs `$20FF+$01` with and without `extraOnCross`, and a zp word whose high byte wraps `$FF`→`$00`.
- [x] 1.2 Register zp,X/Y: `LDA` `$B5`, `STA` `$95`, `LDY` `$B4`, `STY` `$94`, `LDX` `$B6`, `STX` `$96` (2 bytes, 4 cycles). Verify wrap `$FF+X`, store flag preservation, incomplete `$B5` unchanged, and CYC=4.

## 2. Absolute indexed and indirect

- [x] 2.1 Register abs,X/Y loads `LDA` `$BD`/`$B9`, `LDX` `$BE`, `LDY` `$BC` (3 bytes, 4 cycles + page-cross extra) and stores `STA` `$9D`/`$99` (3 bytes, 5 cycles). Verify no-cross load CYC=4, cross load CYC=5, STA `$20FF+X=1` writes `$2100` with CYC=5, wrap of a 3-byte encoding from PC `$FFFF`, and incomplete `$BD $00` unchanged.
- [x] 2.2 Register `(ind,X)` `LDA` `$A1`/`STA` `$81` (2 bytes, 6 cycles) and `(ind),Y` `LDA` `$B1` (5+page) / `STA` `$91` (6). Verify pointer wrap at `$FF`, LDA (ind),Y page-cross extra, STA (ind),Y no extra, and incomplete `$A1` unchanged.

## 3. Catalog, behavior, and record

- [x] 3.1 Move the sixteen opcodes to Implemented in `docs/missing-6502-opcodes.md` and delete empty LDA/STA/LDX/LDY/STX/STY Missing subsections. Verify `test/missing-opcodes.test.js` still passes.
- [x] 3.2 Add a Cucumber scenario that walks a zero-page table with `LDA` zp,X. Verify `npm run test:bdd` prints it passing.
- [x] 3.3 Add ADR 0017 for NMOS zp pointer wrap and indexed cycle rules. List it in `docs/adr/README.md` and `AGENTS.md`. Verify the ADR states `formatState` still omits X and Y.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.
