# 26. Call into memory as a subroutine

Date: 2026-12-07

## Status

Accepted

## Context

Host programs and the hex monitor both needed a JSR-style stack frame so RTS would return to the previous PC. That setup was copied into `monitor.js` and example runners instead of living on the processor.

## Decision

Export `callFromMemory(cpu, addr)` from `cpu.js`. It pushes `(pc - 1)` in JSR order, sets PC to `addr`, and runs `runFromMemory` until that saved PC, BRK, or an unknown opcode. The monitor GO command and assembled examples use it. `runFromMemory` stays the fetch loop.

## Consequences

- Example runners do not poke `$01FE`/`$01FF` or `s`.
- GO still charges cycles only for executed instructions, not the two host pushes.
