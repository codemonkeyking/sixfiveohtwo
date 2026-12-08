# 27. Computer owns kernal ROM; CPU stays blank RAM

Date: 2026-12-07

## Status

Accepted

## Context

Kernal text belongs on the machine, not in each example. Passing a source path into `createCpu` would make `cpu.js` read files and assemble, against ADR 0003 and ADR 0025. Opcode tests need empty memory.

## Decision

`createCpu()` stays a blank 64KiB processor. `createComputer(kernalPath)` in `computer.js` creates that processor and assembles kernal source (default `rom/kernal.asm`). The session and examples that need CHROUT call `createComputer`. Optional `kernalPath` is a host file or URL.

## Consequences

- `cpu.js` does not import `assemble.js` or `node:fs`.
- Monitor command tests can still use `createCpu` so dumps of `$F800` stay zero.
