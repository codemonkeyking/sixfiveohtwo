# Design

## Context

See proposal.md Why. `index.js` uses `readline` with prompt `* ` and calls `handleLine` per line, which sets `pc = $F000` and queues the line. `rom/monitor.asm` already `JMP monitor` after dispatch. `get_line` does not print `*` or echo. GO yields `$28 = 1` so the host can `callFromMemory` (BRK and unknown opcodes stop `runFromMemory`). `test/repl.test.js` waits on readline `close`. Coverage still includes `index.js`.

## Goals / Non-Goals

**Goals:**

- Process entry is create computer, PC `$F000`, hosted run until quit.
- Keyboard and display are the only host I/O for the session. No line parser in `index.js`.

**Non-Goals:**

- Raw tty / Apple `3D0G` warm-start vector.
- Removing `handleLine` from unit and Cucumber tests.
- Moving save/load off the host yield.

## Decisions

- **`index.js` launches, it does not REPL.** `main` creates the computer, sets `cpu.pc = 0xF000`, and calls a session pump (in `monitor.js` or `computer.js`). No `node:readline`. No `handleLine`. Stdin `data` bytes become RDKEY fills; COUT/CHROUT A is written to stdout (LF for `$0D`). Quit yield closes the process. Alternative: keep readline and feed lines — rejected; that is still a JS REPL.
- **Pause returns to the event loop.** `runFromMemory` is synchronous. On pause at empty `$FD0C`, the pump returns and waits for the next `input` chunk, then stores `byte | $80` at `$27` and resumes **without** changing PC. Alternative: busy-wait — rejected; it burns the step budget. Alternative: one line then reset `$F000` — that is today’s adapter.
- **ROM prints `*` and echoes.** Before `get_line`, write `*` and a space through `$FDED`. Echo accepted keys (not CR until the dump/error CR). Backspace decrements `$3B` and may emit `$08`. Alternative: JS prompt — rejected by spec.
- **GO still yields.** BRK and unknown opcodes stop the runner; the adapter still `callFromMemory`s the parsed address and writes `$2D`/`$2E` so `print_state` can run in ROM. Save, load, quit stay yields. Alternative: ROM `JSR` to the address — deferred; BRK would abort the whole session unless the pump reconstructed monitor PC.
- **`handleLine` stays for tests.** It injects a line plus CR into the same pump (or a one-shot hosted run). Session tests drive `main({input, output})` with a `Readable` of bytes, not readline `close`. Banner `6502 monitor` may stay as a host TTY line; the `*` MUST come from COUT.

## Risks / Trade-offs

- [Pause with no stdin starves] → On input `end` without quit, stop the pump the way a closed tty would.
- [Echo + dump doubles characters] → Echo only in `get_line`; dumps already print their own CR.
- [GO yield looks like JS still owns commands] → Only files, GO stop codes, and process exit; parsing stays in ROM.
- [`index.js` shrinks under coverage] → Pump helpers used by `main` stay in files the suite already covers, or session tests exercise `main` branches.

## Migration Plan

Ship ROM prompt/echo, session pump, and `index.js` together. Rollback is the readline `handleLine` loop.

## Open Questions

None.
