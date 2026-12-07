# Tasks

## 1. Monitor commands

- [x] 1.1 Add `monitor.js` with `handleLine(cpu, line)` that examines one address, dumps `start.end`, deposits `addr: bytes` using `parseHexBytes`, and returns `R` through `formatState`. Verify `test/monitor.test.js` covers examine, range dump (8-byte rows), wrap at `$FFFF`, deposit without changing A/N/Z/PC/cycles, and `R` after reset.
- [x] 1.2 Reject unknown lines (including `A9 42` and `800:`) with an `Error` that names the line, leave memory and registers unchanged, and treat `X`, `q`, `quit`, and `exit` as quit. Verify unit tests for those cases pass and `npm run lint` accepts `monitor.js` and `test/monitor.test.js`.

## 2. Session loop

- [x] 2.1 Point `index.js` at `handleLine`: print the monitor prompt, print result lines or the error, close on quit, and stop calling `executeBytes` on typed input. Verify `test/repl.test.js` (or renamed session tests) covers the TTY prompt, a rejected `A9 42` that does not change state, `R`, and `X`.
- [x] 2.2 Add Cucumber scenarios for dump, deposit, wrap deposit, and `R` in operator language, calling `handleLine` from the steps. Verify `npm run test:bdd` prints those scenarios as passing.

## 3. Record the boundary

- [x] 3.1 Add ADR 0008 for the JavaScript hex monitor (`monitor.js` vs `cpu.js` vs `index.js`) and list it in `docs/adr/README.md` and `AGENTS.md`. Verify the ADR states `executeBytes` is not invoked from a monitor line.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0, including the coverage floors on `cpu.js` and `index.js`.
