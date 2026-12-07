# Tasks

## 1. Extract modules

- [x] 1.1 Add `cpu/helpers.js` with `opcodeRow`, `loadAccumulator`, `adc`, `sbc`, `compare`, `signedOffset`, `branch`, `pull`, and `STACK_PAGE`
- [x] 1.2 Add `cpu/registers.js`, `cpu/flags.js`, `cpu/branches.js`, `cpu/math.js`, and `cpu/control.js` exporting opcode Maps for the families in design.md
- [x] 1.3 Merge those Maps in `cpu.js`, keep decode/execute/GO/`createCpu`/parse/format there, and throw on duplicate opcodes

## 2. Tooling and records

- [x] 2.1 Point unit-test coverage at `cpu/*.js` as well as `cpu.js`
- [x] 2.2 Add ADR 0014, index it, and note in ADR 0003 that handlers now live in category modules
- [x] 2.3 Update `AGENTS.md` so new opcodes register in the matching `cpu/` module

## 3. Verify

- [x] 3.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm audit`
