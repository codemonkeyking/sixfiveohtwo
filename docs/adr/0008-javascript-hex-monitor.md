# 8. Replace the execute REPL with a JavaScript hex monitor

Date: 2026-12-06

## Status

Superseded by ADR 0033

## Context

The first program treated every typed hex line as instructions and called `executeBytes`. A 6502 machine's first interface is a monitor: inspect memory, deposit bytes, and read registers. A later monitor will live in 6502 assembly; this record is the host stand-in.

## Decision

`monitor.js` owns command parsing and memory inspect/deposit. It exports `handleLine(cpu, line)`. `index.js` owns stdin, stdout, and the readline loop, and prints `handleLine` results. `cpu.js` owns processor execution and still exports `createCpu`, `executeBytes`, `parseHexBytes`, and `formatState`. `handleLine` does not call `executeBytes`. A typed hex instruction stream is an invalid monitor command.

## Consequences

- Depositing `A9 42` at an address stores those bytes. It does not load the accumulator.
- `executeBytes` remains the way unit tests and a later run command execute instructions.
- Tests call `handleLine` without starting readline.
