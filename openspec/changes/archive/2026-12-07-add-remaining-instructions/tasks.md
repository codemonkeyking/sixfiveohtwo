# Tasks

## 1. Helpers

- [x] 1.1 Add `push` next to `pull` in `cpu/helpers.js`. Verify a unit test that pushes `$42` from S=`$FF` writes `$01FF` and leaves S=`$FE`.
- [x] 1.2 Add pack/unpack for NV-BDIZC (PHP sets bits 4 and 5; unpack ignores them). Verify packing N and C yields `$B1` and unpacking `$05` sets C and I only.
- [x] 1.3 Add a same-page 16-bit read for indirect JMP. Verify `$30FF`/`$3000` yield `$4000` and `$3100` is unused.

## 2. JMP and JSR

- [x] 2.1 Register `JMP` abs `$4C` (3 bytes, 3 cycles, `flow`) in `cpu/control.js`. Verify `$4C $00 $20` sets PC=`$2000`, S stays `$FF`, CYC=3, and `$4C $00` throws with PC and cycles unchanged.
- [x] 2.2 Register `JMP` ind `$6C` (3 bytes, 5 cycles, `flow`) using the page-wrap read. Verify `$6C $00 $30` → PC=`$4000` and `$6C $FF $30` with `$30FF`/`$3000` → PC=`$4000` not `$9900`.
- [x] 2.3 Register `JSR` `$20` (3 bytes, 6 cycles, `flow`): push `cpu.pc + 2` high then low, set PC to the operand. Verify from PC=`$0800` the stack is `$01FF=$08`, `$01FE=$02`, S=`$FD`, PC=`$2000`, CYC=6; then `$60` at `$2000` yields PC=`$0803`; incomplete `$20 $00` leaves S=`$FF`.

## 3. Stack and RTI

- [x] 3.1 Register `PHA` `$48` (3 cycles) and `PLA` `$68` (4 cycles). Verify `$48` with A=`$42` writes `$01FF` and S=`$FE`; `$48 $A9 $00 $68` restores A=`$42` with Z clear and S=`$FF`.
- [x] 3.2 Register `PHP` `$08` (3 cycles) and `PLP` `$28` (4 cycles). Verify `$38 $A9 $80 $08` writes `$B1`; PLP of `$05` at `$01FF` sets C and I, leaves D clear, S=`$FF`.
- [x] 3.3 Register `RTI` `$40` (6 cycles, `flow`): unpack P then pull PC with no +1. Verify frame `$01`/`$00`/`$20` → PC=`$2000` and C set; frame `$00`/`$FF`/`$07` → PC=`$07FF` not `$0800`.

## 4. Catalog, monitor, and record

- [x] 4.1 Move JMP, JSR, PHA, PHP, PLA, PLP, and RTI to Implemented. Keep `## Missing` with no opcode tables. Verify `test/missing-opcodes.test.js` reports no unimplemented legal opcodes.
- [x] 4.2 Add a Cucumber scenario that JMPs to a load then RTS, and a hex-monitor scenario for `G 800` through JSR/RTS/RTS. Verify `npm run test:bdd` prints both passing.
- [x] 4.3 Add ADR 0020 for NMOS JMP wrap, PHP B/unused bits, and BRK remaining a monitor stop. List it in `docs/adr/README.md` and `AGENTS.md`. Verify it states decimal, IRQ, and `formatState` P stay out of scope.

## 5. Integration

- [x] 5.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.
