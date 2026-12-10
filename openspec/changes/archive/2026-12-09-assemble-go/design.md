# Design: Host assembler GO

## Context

`assemble.js` two-pass encodes into RAM and does not import `monitor.js` (ADR 0025). GO today is `callFromMemory` in `cpu.js`, used by `load.js` and tests after assemble. `GO` is two letters so it never matches the three-letter mnemonic regex; it currently fails as `unknown mnemonic`. `internal/assemble` must stay in lockstep.

## Goals / Non-Goals

**Goals:**

- Parse `GO` and `GO <addr>` as a directive (zero bytes, not an opcode).
- After successful writes, one `callFromMemory` from the resolved address.
- Default address: last origin in the file, else `$0C00`.
- Failed encode restores / leaves memory as today and does not GO.
- Same behavior in Go `Assemble`.

**Non-Goals:**

- Monitor `G` / `addrG` (still ROM).
- Multiple GO lines as a script of runs (last `GO` wins, or reject extras — pick last wins).
- Hosted RDKEY/YIELD during assembler GO (plain `callFromMemory`, not `runHosted`).
- Putting `GO` into `examples/*.asm` (runners already GO).

## Decisions

1. **Directive, then execute.** Pass 1/2 treat `GO` like EQU: no PC advance. Remember `goAddr`. After `cpu.memory.set`, if `goAddr` was set, `callFromMemory(cpu, goAddr)`. Import `callFromMemory` from `cpu.js` only.

2. **Address.** `GO $2000` / `GO START` uses `parseValue`. Bare `GO` uses the last `* =` / `.org` seen in the file, else `0x0C00` (`load.js` `PROGRAM_LOAD`).

3. **Last GO wins.** A second `GO` replaces the address. Simpler than erroring.

4. **Go port.** Same rules in `internal/assemble` after writes; `cpu.CallFromMemory` with default `RunOptions`.

5. **ADR 0041.** Assembler may GO after encode; still no `monitor.js`. ADR 0025 stays accepted; 0041 extends it.

6. **Tests, not examples.** `test/assemble.test.js` and `internal/assemble` tests cover the four spec scenarios. Cucumber only if we want a “programmer types GO in source” story; unit tests are enough.

## Risks / Trade-offs

- [Assemble now executes] → Only when source contains `GO`; existing files unchanged.
- [GO during pass 2 before all writes] → Record address only; run after every write lands.
- [JMP vs GO] → JMP is an opcode; GO is host-only.

## Migration Plan

Ship Node and Go together. No source in `examples/` needs `GO`. Rollback: drop the directive and ADR 0041.
