# 14. Split CPU instruction modules

Date: 2026-12-07

## Status

Accepted

## Context

ADR 0003 put processor state, decode, and every opcode handler in `cpu.js`. That file grew with each instruction family. Remaining NMOS opcodes would keep enlarging one module that also owns execute and GO.

## Decision

`cpu.js` remains the public processor module (`createCpu`, `executeBytes`, `runFromMemory`, `parseHexBytes`, `formatState`) and owns decode, apply, and GO. Opcode handlers live in category modules under `cpu/`: registers, flags, branches, math, and control. Shared ALU and addressing helpers live in `cpu/helpers.js`. `cpu.js` merges those Maps at import time and throws if an opcode is registered twice. Callers do not import `cpu/`.

## Consequences

- A new opcode is added in the matching `cpu/` module, not as a growing table in `cpu.js`.
- Unit-test coverage includes `cpu.js` and `cpu/*.js`.
- Instruction semantics are unchanged; existing tests still import `cpu.js`.
