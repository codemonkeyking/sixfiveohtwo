# Tasks

## 1. ROM prompt and echo

- [x] 1.1 In `rom/monitor.asm`, print `*` and space through `$FDED` before `get_line`, and echo accepted keys (not CR). Verify a hosted run that types `10` then CR writes `*` to the glyph plane before the dump, and `$0200` is `$31`.
- [x] 1.2 Keep `JMP monitor` after dispatch so a second line is read without the host resetting PC. Verify two queued lines `10` then `11` fill `$0200` for the second command after the first dump, with PC still in `$F000`–`$F7EF` between them.

## 2. Session pump

- [x] 2.1 Add a pump that, on pause at empty `$FD0C`, returns to the caller instead of spinning, and on later `readKey` fills `$27` and resumes without changing PC. Verify a test that pauses, then supplies `$31`, continues from the same PC.
- [x] 2.2 Wire stdin `data` bytes into that pump and write COUT/CHROUT A to the session output (`$0D` as newline). On yield 4, end the session. On input `end` without quit, end it. Verify `test/repl.test.js` can send `X\n` and finish without readline.

## 3. Process entry

- [x] 3.1 Change `index.js` `main` to `createComputer`, `pc = $F000`, and the pump. Remove `readline` and `handleLine`. Keep an optional TTY banner. Verify `index.js` has no `readline` import and a TTY session still shows `*` from COUT.
- [x] 3.2 Point `test/repl.test.js` at `main({input, output})` with a `Readable` of bytes. Verify prompt `*` appears, `A9 42` is rejected with registers unchanged, and `R` then `X` prints state and ends.
- [x] 3.3 Keep `handleLine` as a test injector (line plus CR into the hosted run). Verify `test/monitor.test.js` and `features/hex-monitor.feature` still pass.

## 4. Docs

- [x] 4.1 Update README so `node index.js` starts the resident monitor, not a JS REPL, and names `index.js` as launch. Verify those sentences exist.
- [x] 4.2 Add ADR 0034 (firmware-owned session), mark 0033’s readline session split superseded for process entry, and update `docs/adr/README.md` and `AGENTS.md` (`index.js` is launch, not a readline loop). Verify 0034 is listed.

## 5. Integration

- [x] 5.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm audit`. Verify they pass.
