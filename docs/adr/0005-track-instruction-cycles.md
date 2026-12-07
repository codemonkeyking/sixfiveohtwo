# 5. Track a cumulative instruction cycle total

Date: 2026-12-06

## Status

Accepted

## Context

The processor can execute instructions, and nothing on that state records how many clock cycles they took. Later timing work needs one total that already includes every instruction that has run.

## Decision

`createCpu` sets `cycles` to 0. Each instruction that completes adds its cost: `LDA` immediate (`$A9`) adds 2, and `LDA` zero page (`$A5`) and `STA` zero page (`$85`) each add 3. A byte sequence that fails to execute adds nothing. The total is cumulative across later calls on the same processor. `formatState` prints it in decimal as `CYC=`.

## Consequences

- The processor object now carries `cycles`, and the REPL state line includes `CYC=`.
- A new opcode adds its cost in the same table row as its behavior.
- This total is a sum of instruction costs, not a cycle-by-cycle bus trace.
