# Tasks

## 1. Processor

- [x] 1.1 Add `cycles: 0` to `createCpu`, append ` CYC=` and the decimal total in `formatState`, and replace the `$A9` branch with an opcode table whose rows are `$A9` (2 bytes, 2 cycles, load the operand), `$A5` (2 bytes, 3 cycles, load `memory[operand]`), and `$85` (2 bytes, 3 cycles, store `A` to `memory[operand]` without changing `N` or `Z`). Decode the whole buffer before any write. On commit, store the instruction bytes, run the row, add its cycles, then advance `pc` by the row's byte count with 16-bit wrap. Verify with `npm test`: existing `LDA` immediate cases still pass, `formatState` after `$A9 $00` is `A=$00 N=0 Z=1 PC=$0002 CYC=2`, a new processor reports `cycles === 0`, `$85` and `$A5` match the zero-page scenarios (including `$00FF`, flag preservation, and `$85 $00` at `pc` `$FFFF`), missing operands and `$EA` leave `cycles` and the rest of the processor unchanged, and `$A9 $42 $85 $10` followed by `$A5 $10` leaves `cycles === 8`.

- [x] 1.2 Record the `cycles` field as ADR 0005 under `docs/adr/`, mark it Accepted, and add its row to `docs/adr/README.md`. Verify the index lists 0005 as Accepted and the record states that the total is cumulative, starts at 0, and is printed as `CYC=`.

## 2. Behavior scenario

- [x] 2.1 Add `@cucumber/cucumber`, the `test:bdd` script running `cucumber-js`, `features/zero-page-load-store.feature`, and step definitions that call `createCpu` and `executeBytes`. The scenario executes `A9 42 85 10 A9 00 A5 10` on a reset processor. Verify `npm run test:bdd` passes with accumulator `$42`, memory `$0010` equal to `$42`, and cycle total 10.

## 3. Integration

- [x] 3.1 Verify `npm test` and `npm run test:bdd` both pass, and that `printf 'A9 42\n85 10\n' | node index.js` prints `CYC=2` after the load and `CYC=5` after the store.
