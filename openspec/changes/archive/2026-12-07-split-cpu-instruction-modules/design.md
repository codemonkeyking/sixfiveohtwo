# Design

## Context

See proposal.md Why. `cpu.js` is ~544 lines: helpers, a 27-opcode `Map`, then `createCpu` / decode / `executeBytes` / `runFromMemory`. Coverage gates `cpu.js` and `index.js`. ADR 0003 still owns “processor vs session”; it also said new instructions land in `cpu.js`.

## Goals / Non-Goals

**Goals:**
- One module per instruction family the user named, plus control for BRK/RTS/NOP
- Unchanged public exports and opcode semantics
- Coverage still fails if instruction code is untested

**Non-Goals:**
- New opcodes, addressing modes, or monitor commands
- Exporting helpers or decode tables
- A plugin loader or dynamic register API beyond assembling Maps at import time

## Decisions

### Layout: `cpu.js` plus `cpu/*.js`

```
cpu.js                 # createCpu, decode, execute, GO, parse, format, merge maps
cpu/helpers.js         # opcodeRow, loadAccumulator, adc, sbc, compare, branch, pull, STACK_PAGE
cpu/registers.js       # LDA A9/A5/AD, STA 85/8D
cpu/flags.js           # CLC, SEC, CLV
cpu/branches.js        # BPL, BMI, BVC, BVS, BCC, BCS, BNE, BEQ
cpu/math.js            # ADC, SBC, CMP
cpu/control.js         # BRK, RTS, NOP
```

Alternative: one file per mnemonic — too many modules for 27 opcodes. Alternative: keep helpers in `cpu.js` and pass `opcodeRow` in — category files would still need `loadAccumulator` / `branch` / `adc`. A shared internal module is smaller.

CMP sits in math (ALU compare), not registers. Control is the leftover family (not LD/ST, flags, branches, or ADC/SBC).

### Merge maps in `cpu.js`; reject duplicate opcodes

Each category exports a `Map` of opcode → row. `cpu.js` copies entries into one table and throws if a key already exists. Decode and GO keep using that single table. `executeBytes` stays the stable entry point.

### Callers stay on `cpu.js`

Do not change imports in `index.js`, `monitor.js`, `test/*.js`, or step definitions.

### Coverage includes `cpu/`

Add `--test-coverage-include=cpu/*.js` (or equivalent) next to `cpu.js` so husky/CI still require 90/80/90 on instruction code. Existing `cpu.test.js` already exercises every current handler.

### ADR 0014; do not rewrite ADR 0003

New record: instruction handlers live in category modules; `cpu.js` is the public runtime. ADR 0003 stays Accepted (processor vs REPL). Update its consequences with a pointer, or leave 0003 and let 0014 override the “all instructions in cpu.js” sentence. Prefer 0014 Accepted and a one-line pointer in 0003 Consequences rather than superseding the whole REPL split.

Update `AGENTS.md`: instruction behavior in `cpu/*.js`; `cpu.js` owns decode/execute; add opcode by registering a handler in the matching category module.

## Risks / Trade-offs

- [Helpers become a grab-bag] → Keep only functions two or more opcode files (or decode) need; leave `operandFromCopies` in `cpu.js`.
- [Coverage glob misses files] → Confirm `npm test` lists `cpu/*.js` in the coverage report after the move.
- [JSLint per file] → Match `/*jslint bitwise, indent2, long, node*/` and `.js` import extensions.

## Migration Plan

Move code in one change; rollback is revert. Existing tests are the behavior net.

## Open Questions
