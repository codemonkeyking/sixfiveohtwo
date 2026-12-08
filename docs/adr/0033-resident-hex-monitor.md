# 33. Resident hex monitor in upper memory

Date: 2026-12-07

## Status

Accepted

## Context

ADR 0008 put command parsing in `monitor.js` as a host stand-in until a 6502 monitor existed. The kernal already occupies `$F800`–`$FFEF`. `$F000`–`$F7FF` was free RAM. Programs need a keyboard read, in the role of Apple ][ `RDKEY`.

## Decision

Assemble `rom/monitor.asm` at `$F000`–`$F7EF` with a yield `RTS` at `$F7F0`. `createComputer` loads it after the kernal. Commands are parsed on the 6502. The line is read through kernal `RDKEY` at `$FD0C` (latch `$27`) into `$0200`. Dumps and `R` print through `COUT`. `monitor.js` is the host adapter: it queues keys, pauses `runFromMemory` at `$FD0C` and `$F7F0`, performs GO with `callFromMemory`, and performs save/load/quit. Process entry is firmware-owned (ADR 0034); `index.js` does not own readline.

## Consequences

- `$F000`–`$F7FF` is monitor code, not free RAM.
- `$0200`–`$02FF` is the line buffer while a line is read.
- `handleLine` still exists so tests do not spawn readline.
- ADR 0008 is superseded for parsing ownership only.
