# Tasks

## 1. Catalog

- [x] 1.1 Add `docs/missing-6502-opcodes.md` stating the NMOS legal-opcode baseline and listing implemented opcodes from `cpu.js`
- [x] 1.2 Document every missing mnemonic from design.md (AND through TYA) with opcode hex and addressing mode
- [x] 1.3 Document partial ADC, CMP, LDA, SBC, and STA remaining opcodes only

## 2. Drift check

- [x] 2.1 Add `test/missing-opcodes.test.js` with the frozen legal NMOS opcode set
- [x] 2.2 Assert the catalog’s missing `$XX` values equal legal opcodes that `executeBytes` rejects as unknown
- [x] 2.3 Run `npm test` and `npm run test:bdd`
