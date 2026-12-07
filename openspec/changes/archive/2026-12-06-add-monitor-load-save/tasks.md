# Tasks

## 1. Monitor save and load

- [x] 1.1 Parse `S start.end path` in `handleLine` before range dump: copy the inclusive wrapped range to a buffer, `writeFileSync` raw bytes, leave registers and memory unchanged. Reject missing range or path. Verify `test/monitor.test.js` saves `$A9 $42` from `$0800.$0801`, saves `$AA $BB` from `$FFFF.$0000`, and rejects `S 800.801` with no write.
- [x] 1.2 Parse `L addr path`: `readFileSync` first, reject empty or missing files without writing memory, then poke bytes from `addr` with wrap. Verify unit tests load `$A9 $42` at `$0800`, load `$AA $BB` at `$FFFF` onto `$0000`, reject a missing file and an empty file with `$0800` still `$00`.

## 2. Behavior scenarios

- [x] 2.1 Add Cucumber scenarios for save of a short range, save wrap, load at an address, load wrap, and load of a missing file, using a temp directory for paths. Verify `npm run test:bdd` prints them as passing.

## 3. Record persistence

- [x] 3.1 Add ADR 0010 that host files are raw memory images owned by `monitor.js` via `node:fs`, and list it in `docs/adr/README.md` and `AGENTS.md`. Verify the ADR states `cpu.js` does not import the filesystem and `handleLine` stays synchronous.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm run audit` and verify all four exit 0.
