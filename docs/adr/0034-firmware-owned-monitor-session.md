# 34. Firmware-owned monitor session

Date: 2026-12-07

## Status

Accepted

## Context

ADR 0033 put command parsing in `rom/monitor.asm` but left `index.js` as a readline loop that called `handleLine` per line and restarted the ROM at `$F000`. The resident routine already loops with `JMP monitor`.

## Decision

`index.js` creates the computer, sets PC to `$F000`, and starts a hosted pump. Stdin bytes fill RDKEY. COUT writes stdout. The ROM prints `*` and echoes. `handleLine` remains a test injector. GO, save, load, and quit still yield at `$F7F0`.

This supersedes ADR 0033’s decision that `index.js` owns readline.

## Consequences

- The operator session is the 6502. The host is a keyboard, CRT, and file/GO helper.
- Tests still call `handleLine` without starting stdin.
