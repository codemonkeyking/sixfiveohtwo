# Tasks

## 1. Compare

- [x] 1.1 Add `cpu.c` (reset clear) and CMP `$C9` / `$C5`: A unchanged, Z when equal, C when A >= M unsigned, N from bit 7 of `(A - M) & 0xff`. Verify `test/cpu.test.js` covers reset carry, `$C9 $42` with A `$42`, `$C9 $01` with A `$42`, `$C9 $02` with A `$01`, `$C5 $10` equal, and that `$C9` alone leaves state unchanged.

## 2. Relative branch

- [x] 2.1 Add BEQ `$F0` and BNE `$D0` as 2-byte `flow` opcodes: signed offset from `pc + 2`, wrap at 16 bits, extra 1 cycle if taken and 1 more on page cross of `next` vs `target`. Verify unit tests cover BEQ taken/not taken from `$0800` with offset `$02`, BNE taken/not taken, `$F0 $80` from `$0000` to `$FF82`, not-taken CYC=2, taken same-page CYC=3, `$F0 $01` from `$00FD` to `$0100` with CYC=4, and `$F0` alone leaves PC `$0800`.

## 3. Behavior and record

- [x] 3.1 Add Cucumber for CMP then BEQ to RTS via GO, and for BNE falling through to a second load. Verify `npm run test:bdd` prints them as passing.
- [x] 3.2 Add ADR 0011 for carry, relative branches, and variable branch cycles; list it in `docs/adr/README.md` and `AGENTS.md`. Verify the ADR states `formatState` still omits C.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.
