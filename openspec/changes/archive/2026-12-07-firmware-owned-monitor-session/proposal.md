# Proposal

## Why

`index.js` still owns a readline REPL: each typed line is a JavaScript event that restarts the ROM at `$F000`. The resident monitor already loops; the host treats it as a per-line subroutine. The operator session should be the 6502, with the host only creating the machine and filling the keyboard.

## What Changes

- **BREAKING:** `index.js` no longer uses `readline`, `handleLine`, or a `* ` JS prompt. It creates the computer, sets PC to `$F000`, and runs until the ROM yields quit.
- `rom/monitor.asm` prints the `*` prompt, echoes keys through `$FDED`, and stays in `JMP monitor` across commands. The ROM still parses GO; the host only runs the address so BRK and unknown opcodes can stop.
- Stdin bytes fill RDKEY (`$27`) when the CPU pauses at `$FD0C`. CHROUT/COUT writes go to stdout (or the text page). The host does not parse commands.
- `handleLine` remains a test helper that injects a line into the same hosted run; it is not the session.
- ADR 0034 records that the session is firmware-owned. ADR 0008/0033’s readline split is superseded for the process entry.

## Capabilities

### New Capabilities

- (none)

### Modified Capabilities

- `hex-monitor`: the live session is launched at `$F000` and driven by RDKEY/COUT, not a JavaScript line loop.
- `project-readme`: document that `node index.js` starts the machine, not a JS REPL.

## Impact

`index.js`, `rom/monitor.asm`, `computer.js` hosted run (resume without resetting PC), `monitor.js` (GO/yield only for files and quit if still needed), `test/repl.test.js`, ADR index, `AGENTS.md`. Cucumber and `handleLine` tests keep injecting keys. `cpu.js` stays free of stdin.
