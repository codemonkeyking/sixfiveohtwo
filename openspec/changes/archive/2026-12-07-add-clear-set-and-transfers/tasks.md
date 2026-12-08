# Tasks

## 1. Flags D and I

- [x] 1.1 Add `d` and `i` as false on `createCpu`. Verify a new processor reports both clear.
- [x] 1.2 Register `CLD` `$D8`, `SED` `$F8`, `CLI` `$58`, and `SEI` `$78` in `cpu/flags.js` (1 byte, 2 cycles). Verify SED then CLD, SEI then CLI, SED `$69 $01` on A=$09 yields A=$0A with D set, CYC=2 for SED, and A/N/Z/C/V unchanged.

## 2. Transfers

- [x] 2.1 Register `TAX` `$AA`, `TAY` `$A8`, `TXA` `$8A`, and `TYA` `$98` using `loadRegister`. Verify TAX of A=$80 sets X and N, TXA of X=$00 sets Z and leaves X, and CYC=2.
- [x] 2.2 Register `TSX` `$BA` with `loadRegister` and `TXS` `$9A` as a stack-pointer write only. Verify TSX from reset sets X=$FF and N, TXS of X=$10 sets S=$10 and leaves N from A=$80, and CYC=2.

## 3. Catalog, behavior, and record

- [x] 3.1 Move CLD, CLI, SED, SEI, TAX, TAY, TSX, TXA, TXS, and TYA to Implemented in `docs/missing-6502-opcodes.md` and delete those Missing subsections. Verify `test/missing-opcodes.test.js` still passes.
- [x] 3.2 Add a Cucumber scenario that loads A, TAX, then TXA. Verify `npm run test:bdd` prints it passing.
- [x] 3.3 Add ADR 0019 for simulator-reset D/I and binary ADC while D is set. List it in `docs/adr/README.md` and `AGENTS.md`. Verify it states `formatState` omits D and I and that decimal arithmetic is out of scope.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.
