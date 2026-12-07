# 3. Separate the processor from the REPL

Date: 2026-12-06

## Status

Accepted

## Context

The first program put instruction execution and the readline loop in `index.js`. Unit tests need to run bytes and inspect registers without reading stdin or printing prompts.

## Decision

`cpu.js` owns processor state, hex parsing, execution, and state formatting. It exports `createCpu`, `executeBytes`, `parseHexBytes`, and `formatState`. `index.js` imports those functions and owns the REPL only. The processor does not import the REPL.

## Consequences

- New instructions register in a `cpu/` category module; `cpu.js` still owns `executeBytes` (see ADR 0014).
- Tests import `cpu.js` and never spawn `index.js`.
- A byte sequence that cannot run throws before any register or memory write.
