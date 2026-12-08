# Tasks

## 1. Helpers and remaining ADC SBC CMP

- [x] 1.1 Add ALU read and RMW helpers in `cpu/helpers.js` that reuse zp wrap, abs index, and pointer fetch. Change `compare` to take a left operand. Verify unit tests cover zp `$FF+$01`, abs `$20FF+$01` extra vs no extra, pointer `$FF`→`$00`, and `compare` of X vs a memory byte.
- [x] 1.2 Register remaining ADC `$75` `$7D` `$79` `$61` `$71` and SBC `$F5` `$FD` `$F9` `$E1` `$F1` in `cpu/math.js`. Verify zp,X add/subtract, abs,X page-cross CYC=5, incomplete `$7D $00` unchanged, and existing `#`/zp/abs ADC/SBC still pass.
- [x] 1.3 Register CMP `$CD` `$D5` `$DD` `$D9` `$C1` `$D1` and CPX/CPY `$E0` `$E4` `$EC` `$C0` `$C4` `$CC`. Verify equal/less flags, A/X/Y unchanged, incomplete `$E0` unchanged.

## 2. Logic and BIT

- [x] 2.1 Register AND, ORA, and EOR in all eight LDA-like modes. Verify immediate AND/ORA/EOR N/Z, C/V unchanged, zp source byte unchanged, `(ind),Y` page-cross extra, and incomplete `$29` unchanged.
- [x] 2.2 Register BIT `$24` `$2C`. Verify A=$00 M=$C0 leaves A=$00 with N, V, and Z set, BIT abs with A=$01 M=$01 clears N/V/Z, and incomplete `$24` unchanged.

## 3. Shifts and increment

- [x] 3.1 Register ASL/LSR/ROL/ROR A and memory modes. Verify ASL A `$80`→`$00` C=1, ROL/ROR through carry, zp writeback, abs,X `$20FF+X=1` writes `$2100` with CYC=7, and incomplete `$06` unchanged.
- [x] 3.2 Register INC/DEC zp zp,X abs abs,X and INX/INY/DEX/DEY. Verify INC `$7F`→`$80` C unchanged, DEC wrap `$00`→`$FF`, INX `$FF`→`$00`, and incomplete `$E6` unchanged.

## 4. Catalog, behavior, and record

- [x] 4.1 Move the implemented opcodes to Implemented in `docs/missing-6502-opcodes.md` and delete empty Missing subsections for those mnemonics. Verify `test/missing-opcodes.test.js` still passes.
- [x] 4.2 Add Cucumber scenarios that AND a table with zp,X, ASL a zero-page byte, and INX wrap. Verify `npm run test:bdd` prints them passing.
- [x] 4.3 Add ADR 0018 for binary ALU, BIT flags, and RMW abs,X cycle cost. List it in `docs/adr/README.md` and `AGENTS.md`. Verify it states decimal mode is out of scope.

## 5. Integration

- [x] 5.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.
