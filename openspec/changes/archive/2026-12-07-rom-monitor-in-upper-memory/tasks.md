# Tasks

## 1. RDKEY

- [x] 1.1 Add `rdkey` in `rom/kernal.asm` at `$FD0C`. Latch `$27`: `$00` empty; otherwise bit 7 set and the key in bits 0–6. Return bits 0–6 in A, store `$00` at `$27`, and do not write glyphs or color. Verify JSR `$FD0C` with `$27=$C1` yields A=`$41` and `$27=$00`, and with `$0400=$2E` leaves `$0400` unchanged.
- [x] 1.2 Verify a loaded default kernal has `$FD0C` nonzero and leaves a preset `$FFFA` unchanged. Verify the alt-kernal fixture still has `$FFD2=$60` and `$FFFA=$00`.

## 2. Hosted run

- [x] 2.1 Add optional `options` to `runFromMemory`: `pause(cpu)` returns `{stop: "pause"}` before the instruction; `limit` overrides `GO_LIMIT` for that call. Omitted options keep the current stops. Verify a pause hook at a chosen PC returns `pause` with that PC and the opcode unexecuted, and a call without options still stops on RTS.
- [x] 2.2 In `computer.js`, loop on pause: at `$FD0C` with `$27=$00`, store `readKey() | $80` and resume; at `$F7F0` with `$28` nonzero, leave the request for the caller. Verify two JSR `$FD0C` calls with keys `$41` then `$42` store `$41` at `$0C10` and `$42` at `$0C11`.

## 3. Resident monitor

- [x] 3.1 Add `rom/monitor.asm` at `$F000` through `$F7EF`, with `RTS` at `$F7F0`. Read the line via `$FD0C` into `$0200` (CR ends, CR not stored, echo via `$FDED`, backspace drops a byte). Parse the current commands and print dumps, `R`, and errors through `$FDED` in the existing strings. Yield GO, save, load, and quit through `$28`–`$2C`. Verify the image’s last code byte is at or before `$F7EF` and `$F800` is still the text kernal.
- [x] 3.2 Make `handleLine` load the kernal, palette, and monitor when `$FD0C` is `$00`, queue the line plus `$0D`, and run until the next empty `RDKEY`. Keep the operator shadow and copy printable fields to `$2F`–`$36`. Restore that shadow on return; GO uses `callFromMemory` and adds only the user program’s cycles. Record A at `$FDED`/`$FFD2`, drop a `*` prompt line, and map the three existing error sentences to `result.error`. File errors stay the host exception. Verify existing `test/monitor.test.js` cases and `features/hex-monitor.feature` still pass, including `10` leaving `$0200=$31` and `$0201=$30`, and `800: A9 42` leaving the cycle total 0.
- [x] 3.3 Point `index.js` at the same adapter and `readKey`. Verify a started session still prints a `*` prompt and that quit still ends it.

## 4. Map and decision

- [x] 4.1 Load `rom/monitor.asm` from `createComputer` after the kernal. Verify a new computer has `$F000` nonzero and `$F800` still the text kernal.
- [x] 4.2 Name `$F000`–`$F7FF`, `$FD0C`, `$0200`–`$02FF`, and `$27` in `docs/memory-map.md` and the README kernal line. Update `AGENTS.md` so command behavior lives in `rom/monitor.asm` and `monitor.js` is the host adapter. Verify each name appears in the memory map.
- [x] 4.3 Add ADR 0033 and mark ADR 0008 superseded by it. The session split stays; parsing moves to the resident routine. Verify `docs/adr/README.md` lists 0033.

## 5. Integration

- [x] 5.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm audit`. Verify they pass.
