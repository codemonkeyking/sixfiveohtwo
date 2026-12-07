# Tasks

## 1. RTS, BRK, and stack

- [x] 1.1 Add `cpu.s` (reset `$FF`), stack push/pull on page `$0100`, RTS `$60` (1 byte, 6 cycles, PC = pulled address + 1, flags unchanged), and BRK `$00` (1 byte, 7 cycles, PC + 1, no stack, no vector). Adjust `executeBytes` so a 1-byte opcode does not write an operand. Verify `test/cpu.test.js` covers reset `s`, RTS to `$0800`, BRK from `$0800` to `$0801` with `CYC=7` and `s` still `$FF`, and that `$EA` in an `executeBytes` stream still leaves state unchanged.
- [x] 1.2 Export `runFromMemory(cpu)` (or equivalent) that fetches from `cpu.memory` at PC and stops on resume-PC (RTS), BRK, unknown opcode, or a 65536-instruction cap. Verify unit tests run `$A9 $42 $60` already in memory until resume, `$A9 $42 $00` until PC `$0803`, and `$A9 $42 $EA` until PC `$0802` without executing `$EA`.

## 2. Monitor GO

- [x] 2.1 Parse `G addr` and `addrG` in `handleLine`: push `(pc - 1)` in JSR order, set PC to `addr`, `runFromMemory` until a stop, print `formatState`. On RTS restore resume PC; on BRK/unknown leave PC and report the reason. Reject `G` with no address. Verify `test/monitor.test.js` covers `G 800` / `800G` for LDA+RTS, LDA+BRK, LDA+`$EA`, and unchanged state on bare `G`.
- [x] 2.2 Add Cucumber scenarios for GO of deposited LDA+RTS, GO stopping on BRK, and GO stopping on `$EA`. Verify `npm run test:bdd` prints them as passing.

## 3. Record the API

- [x] 3.1 Add ADR 0009 for the stack pointer, RTS, BRK, and `runFromMemory`, and list it in `docs/adr/README.md` and `AGENTS.md`. Verify the ADR states GO does not call `executeBytes` on a typed line and that BRK does not take the IRQ vector.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.
