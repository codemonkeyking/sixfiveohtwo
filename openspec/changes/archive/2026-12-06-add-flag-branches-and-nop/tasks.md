# Tasks

## 1. Flags and NOP

- [x] 1.1 Add `cpu.v` (reset clear), CLC `$18`, SEC `$38`, CLV `$B8`, and NOP `$EA` (each 1 byte, 2 cycles). Verify `test/cpu.test.js` covers reset V, SEC then CLC, CLV with seeded V, NOP leaving A/flags and PC `$0001` CYC=2, and that `$EA` in an `executeBytes` stream is no longer rejected.
- [x] 1.2 Point every unimplemented-opcode fixture at `$02` (`test/cpu.test.js` LDA stream and `runFromMemory`, `test/monitor.test.js` GO, Cucumber GO unknown). Verify those tests still fail on `$02` and no longer mention `$EA` as unimplemented.

## 2. Remaining relative branches

- [x] 2.1 Register BCC `$90`, BCS `$B0`, BMI `$30`, BPL `$10`, BVC `$50`, BVS `$70` via `branch()`. Verify unit tests take/skip each pair from `$0800` with offset `$02`, and that `$90` alone leaves PC `$0800`.

## 3. Record

- [x] 3.1 Add ADR 0012 for overflow, CLC/SEC/CLV, NOP `$EA`, and `$02` as the unknown-opcode example; list it in `docs/adr/README.md` and `AGENTS.md`. Verify the ADR states `formatState` still omits C and V.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.
