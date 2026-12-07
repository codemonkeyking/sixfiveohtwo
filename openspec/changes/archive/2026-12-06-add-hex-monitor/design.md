# Design

## Context

See proposal.md for why the execute-on-every-line REPL is the wrong first interface. ADR 0003 still holds: the processor stays in `cpu.js` and does not import stdin, stdout, or readline. `index.js` already owns the readline loop and injects streams for tests. `parseHexBytes` and `formatState` are the public helpers a monitor can reuse. Instruction execution (`executeBytes`) stays on the processor API for tests and a later run command; this change does not call it from the monitor.

## Goals / Non-Goals

**Goals:**

- Keep command parsing and memory I/O in pure functions that tests can call without starting readline.
- Keep a later 6502-resident monitor possible by treating this JavaScript as a host stand-in with the same command language, not as a GUI or a second execution engine.
- Record the REPL-to-monitor shift in an ADR.

**Non-Goals:**

- Assemble, disassemble, or `G`/`go` (those are later changes).
- A 6502 implementation of the monitor in this change.
- C64 TEDMON `M start end` syntax (Apple `start.end` is the dump form).
- Changing opcode behavior or the coverage floors.

## Decisions

### Monitor commands live in `monitor.js`

`handleLine(cpu, line)` parses one trimmed line and returns a result `{error, lines, quit}`. Dump and deposit mutate `cpu.memory` only. `R` reads registers through `formatState`. `index.js` prints `lines` or `error` and closes on `quit`. Alternative: keep parsing in `index.js` — rejected because the REPL tests already strain coverage around I/O, and AGENTS.md wants processor-adjacent logic testable without the loop.

### Apple IIe dump/deposit, C64 registers and exit

- Examine: `addr`
- Range: `addr.end`
- Deposit: `addr: bytes`
- Registers: `R`
- Exit: `X`, plus the existing `q` / `quit` / `exit`

Addresses are 1–4 hex digits with an optional `$`. Hex in dumps and deposits is uppercase, two digits per byte, eight bytes per dump row, each row starting with a four-digit address. Alternative: full TEDMON (`M`, `>`, `.`) — rejected to keep one grammar. Command letters are case-insensitive; hex digits already are.

### Reuse `parseHexBytes` for deposit payloads

Deposit bytes after the colon use the existing token rules (`$`, `0x`, commas, spaces). A new address parser accepts 1–4 hex digits only. Alternative: one parser for both — rejected because `A9 42` is valid byte input today and must be a rejected monitor command, not a deposit or an execute.

### Tests call `handleLine`, scenarios describe the operator

Unit tests in `test/monitor.test.js` cover wrap, rejects, and dump formatting. Cucumber describes dump, deposit, and `R` the way an operator types them. `test/repl.test.js` becomes session tests for prompt, quit, and the banner, and stops expecting `A9 42` to execute. `executeBytes` tests in `test/cpu.test.js` stay.

### ADR 0008 records the monitor

The public surface grows by `handleLine` (or equivalent named exports) on the monitor module. That is a module-boundary change next to ADR 0003, so it gets its own record. `cpu.js` public exports do not need to grow unless address parsing is shared; prefer keeping address parsing in `monitor.js`.

## Risks / Trade-offs

- [No way to run deposited bytes from the monitor] → Leave `executeBytes` for tests and a later `G` change; do not sneak execution back into a hex line.
- [Operators still type `A9 42` from the old REPL] → Spec requires a clear error and unchanged state.
- [Dump of `$0000.$FFFF` is 64KiB of output] → Accept it for a full-range request; do not add a hidden length cap in this change.

## Migration Plan

Replace the execute-on-line path in `index.js` in the same commit as `monitor.js`. After merge, `node index.js` is a monitor. Rollback is the previous `main` that called `executeBytes` per line.

## Open Questions

None. Dump width (8 bytes) and the `*` prompt are implementation details that can change without changing the spec scenarios.
