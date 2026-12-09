# Tasks

## 1. Listing helper

- [x] 1.1 Extend `opcodeRow` with `mnemonic` and `mode`, and set both on every handler in `cpu/*.js`. Verify a unit test that every decode-table opcode has both fields.
- [x] 1.2 Export `disassemble(cpu, start, end)` from `cpu.js`: inclusive wrap, assembler operand syntax, relative targets, `.BYTE $xx` for unknown opcodes, no execute. Verify `LDA #$42` at `$0800`, wrap `$FFFF`/`$0000`, unknown `$02`, and unchanged A/PC/cycles.

## 2. Firmware parse

- [x] 2.1 In `rom/monitor.asm`, dispatch `D addr` and `D start.end` (space after `D`), store `$29`–`$2C`, yield `$28 = 5`. Reject bare `D`. Verify the assembled image still ends at or before `$F7EF` and `$F800` is kernal.

## 3. Host adapter

- [x] 3.1 In `monitor.js`, on yield 5, call `disassemble` and print each listing character through `$FDED`, then clear `$28` and resume. Wire `handleLine` and `startSession`. Verify `handleLine("D 800")` after `A9 42` prints `$0800: A9 42     LDA #$42` with A and CYC unchanged.
- [x] 3.2 Reject incomplete `D`, leave `800D` as examine, keep `L` as load. Verify `D` errors, `handleLine("800D")` dumps `$800D`, and `L 800 path` still loads.
- [x] 3.3 Add Cucumber scenarios in `features/hex-monitor.feature` for one-instruction list, range list, wrap, unknown `$02` as `.BYTE`, and incomplete `D`. Verify `npm run test:bdd` covers those names.

## 4. Docs

- [x] 4.1 Add `D 800` / `D 800.80F` to the README monitor table. Verify the command list names disassemble.
- [x] 4.2 Add ADR 0036 (ROM parses `D`, host formats via `disassemble` and `COUT`), update `docs/adr/README.md` and `AGENTS.md` public CPU exports. Verify 0036 is listed and `disassemble` is named with `createCpu`.

## 5. Integration

- [x] 5.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm audit`. Verify they pass.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
