# Tasks

## 1. Absolute LDA and STA

- [x] 1.1 Decode a 16-bit little-endian operand when `row.bytes` is 3 in `executeBytes` and `runFromMemory`. Verify `$AD $00` and `$AD` alone throw without changing PC, A, or memory.
- [x] 1.2 Register `LDA` `$AD` and `STA` `$8D` (3 bytes, 4 cycles). Verify `test/cpu.test.js` covers store/load `$2000`, wrap of `$8D` from PC `$FFFF`, LDA of `$80` and `$00`, and CYC=4.
- [x] 1.3 Add a Cucumber GO of deposited `$AD $00 $20 $60` with `$2000=$42`. Verify `npm run test:bdd` prints it passing with A `$42` and CYC=10.

## 2. ADC and SBC

- [x] 2.1 Add `adc`/`sbc` helpers and `$69`/`$65`/`$6D`. Verify unit tests cover `$01+$01` C=0, `$FF+$01` carry and Z, incoming C, `$7F+$01` V, `$80+$80` V, zp/abs leaving memory, and `$69` alone unchanged.
- [x] 2.2 Register `$E9`/`$E5`/`$ED`. Verify `$03-$01` with C set, `$00-$00` with C clear → `$FF` C clear, `$42-$42` with C set, `$80-$01` V, zp/abs, and `$ED $00` unchanged.

## 3. Record

- [x] 3.1 Add ADR 0013 for 3-byte absolute fetch and binary ADC/SBC (decimal deferred). List it in `docs/adr/README.md` and `AGENTS.md`. Verify the ADR states `formatState` still omits C and V.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.
