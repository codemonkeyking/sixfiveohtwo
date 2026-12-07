# Design

## Context

See proposal.md for why GO, RTS, BRK, and unimplemented opcodes belong together. `executeBytes` still decodes a supplied byte list, writes those bytes at PC, then runs them. That path always treats instructions as two bytes and always writes an operand byte, so 1-byte RTS and BRK cannot use it as-is. Unimplemented opcodes currently fail the whole `executeBytes` decode before any write. There is no stack pointer. `handleLine` inspects and deposits memory and must not start treating a bare hex line as code.

## Goals / Non-Goals

**Goals:**

- Fetch and execute instructions that already sit in `cpu.memory`, so GO does not re-deposit the program.
- Share RTS and BRK implementations between `executeBytes` (tests) and GO (monitor).
- Stop GO on RTS (resume PC), BRK (PC after BRK), or an unknown fetch (PC on that byte).
- Record the stack pointer and in-memory execute entry on the public CPU API in an ADR.

**Non-Goals:**

- JSR, RTI, the IRQ/BRK vector at `$FFFE`/`$FFFF`, or the unused BRK signature byte.
- Showing `S` on the `R` / `formatState` line.
- A cycle budget as specified behavior (only a host safety cap so a missing stop cannot hang the process).
- Changing `executeBytes` so an unknown opcode in a typed stream runs earlier bytes; that path stays atomic.

## Decisions

### Stack pointer `cpu.s`, page `$0100`

Reset `s` to `$FF`. Push: `s = (s - 1) & 0xff`, then write `memory[0x0100 + s]`. Pull: read that address, then `s = (s + 1) & 0xff`. Alternative: a JS array stack — rejected because deposited programs can inspect `$01xx`.

### RTS and BRK are one byte; `executeBytes` writes only instruction bytes

`$60` and `$00` have `bytes: 1`. `decode` / `executeBytes` write `bytes` memory locations starting at PC, not a hardcoded opcode+operand pair. Alternative: special-case only in GO — rejected so unit tests can `executeBytes(cpu, [0x60])` and `executeBytes(cpu, [0x00])`.

### GO is a fake JSR, then fetch-from-memory until a stop

Export `runFromMemory(cpu)` that fetches `memory[pc]`, decodes, executes, and charges cycles. It returns why it stopped: `rts` when `pc` equals the GO resume address, `brk` after executing `$00`, `unknown` when the fetched opcode has no handler. `handleLine` for GO: remember `resume = cpu.pc`, push `(resume - 1) & 0xffff` in JSR order (high byte, then low byte), set `pc = addr`, run until a stop. On `rts`, leave PC at `resume`. On `brk` or `unknown`, leave PC as the loop left it. Charge cycles only for completed instructions, not for the monitor's two pushes or for an unknown fetch. Alternative: run until `$60` only — rejected because BRK and junk opcodes must return to the monitor.

### Command forms `G addr` and `addrG`

Case-insensitive `G`. Addresses reuse the existing 1–4 digit parser. `800G` is not an examine address.

### Host cap on GO

If `runFromMemory` executes 65536 instructions without a stop, throw `Error` naming the start address. State may already have changed. This cap is not a spec requirement.

## Risks / Trade-offs

- [Routine never hits RTS, BRK, or an unknown opcode] → Host cap throws; operator sees an error after partial execution.
- [RTS without a GO frame] → `executeBytes([0x60])` pulls whatever is on the stack; tests must seed `$01FE`/`$01FF`.
- [BRK is not a real 6502 interrupt] → Programs that expect the vector or a stacked PC+2 will not match hardware; that wait for a later interrupt change.
- [GO at `$0000` with `pc` already `$0000`] → Resume equals start; the first RTS that returns to `$0000` stops GO even if that was coincidental. Acceptable for this monitor.

## Migration Plan

Ship stack pointer, RTS, BRK, `runFromMemory`, and GO in one change. `executeBytes` callers keep working for 2-byte opcodes and still reject unimplemented opcodes in a supplied stream. Rollback is the previous `main`.

## Open Questions

None. Dump of `S` on `R` can wait for a later registers change.
