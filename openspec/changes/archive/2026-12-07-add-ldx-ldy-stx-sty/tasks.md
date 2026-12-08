# Tasks

## 1. Index registers and loads

- [x] 1.1 Add `x: 0` and `y: 0` to `createCpu`. Add `loadRegister(cpu, name, value)` in `cpu/helpers.js` and implement `loadAccumulator` with it. Verify a new processor has `x === 0` and `y === 0`, and existing LDA/ADC/SBC tests still pass.
- [x] 1.2 Register `LDX` `$A2`/`$A6`/`$AE` and `LDY` `$A0`/`$A4`/`$AC` in `cpu/registers.js`. Verify unit tests cover `$80`/`$00` flags, zp and abs loads that leave memory unchanged, wrap of a 3-byte encoding from PC `$FFFF`, and incomplete `$A2` / `$AE $00` leaving state unchanged.

## 2. Stores, catalog, and behavior

- [x] 2.1 Register `STX` `$86`/`$8E` and `STY` `$84`/`$8C`. Verify stores write X or Y, leave N/Z and the source register unchanged, cost 3 (zp) or 4 (abs) cycles, and incomplete `$8E $00` leaves state unchanged.
- [x] 2.2 Move `$A0`, `$A2`, `$A4`, `$A6`, `$AC`, `$AE`, `$84`, `$86`, `$8C`, `$8E` to Implemented in `docs/missing-6502-opcodes.md` and leave the remaining LDX/LDY/STX/STY indexed modes in Missing. Verify `test/missing-opcodes.test.js` still passes.
- [x] 2.3 Add Cucumber steps for X and Y and a feature that stores then loads X through zero page. Verify `npm run test:bdd` prints it passing.

## 3. Record

- [x] 3.1 Add ADR 0016 for X and Y on `createCpu` and the ten opcodes. List it in `docs/adr/README.md` and `AGENTS.md`. Verify the ADR states `formatState` still omits X and Y.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.
