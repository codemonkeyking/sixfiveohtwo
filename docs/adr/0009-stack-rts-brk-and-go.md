# 9. Stack, RTS, BRK, and in-memory GO

Date: 2026-12-06

## Status

Accepted

## Context

The monitor could deposit bytes but could not run them. RTS needs a hardware stack. GO must fetch from memory rather than treat a typed line as `executeBytes`. BRK and unimplemented opcodes must return to the monitor instead of hanging or taking an interrupt vector.

## Decision

`createCpu` includes stack pointer `s` at `$FF`. Stack bytes live at `$0100+s`. RTS (`$60`) pulls a return address and sets PC to that address plus one (6 cycles). BRK (`$00`) is a 1-byte stop (7 cycles) that does not push the stack and does not read `$FFFE`/`$FFFF`.

`executeBytes` still decodes a supplied stream, writes only each instruction's bytes at PC, and rejects an unimplemented opcode before any write. GO does not call `executeBytes` on a typed line. It pushes a JSR-style return, sets PC, and calls `runFromMemory`, which fetches from `cpu.memory` until RTS restores the saved PC, BRK completes, or an unknown opcode is fetched (left unexecuted).

## Consequences

- Typed `A9 42` remains an invalid monitor command.
- Programs that expect a hardware BRK interrupt will not match this monitor stop.
- `runFromMemory` is part of the public CPU API used by `monitor.js` and tests.
