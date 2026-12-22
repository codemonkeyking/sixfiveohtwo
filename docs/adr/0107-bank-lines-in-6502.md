# 107. Bank lines run in 6502 from free ROM

Date: 2026-12-21

## Status

Accepted

Supersedes the host-served bank lines (request 25) of [ADR 0067](0067-aux-video-banks.md). Everything else in that record stands.

## Context

`n/start.end`, `n/addr` and `n/addr: bytes` were parsed and printed by Go (`internal/monitor/banks.go`) after the monitor extension yielded request 25. The memory manager ([ADR 0067](0067-aux-video-banks.md)) already moves bank bytes with no added cycles, so 6502 code can do the work. The monitor extension window `$D000`–`$D8FF` was full: it ended at `$D8A0` and the routine needs about 700 bytes.

## Decision

The bank-line routine lives in `rom/monext.asm` at a second origin, `$E800`–`$EDFF`, in free ROM after the shell (which ends at `$E75E`), as the kernal does for HCHAR (`$EF00`) and LINE (`$EE00`). `clscmd` jumps to it. It reads and writes bank 0 as main memory and banks 1–3 through the memory manager, prints eight bytes a row, validates a whole deposit before writing, and prints `invalid command: ` and the line on error. Request 25 and the Go bank code are removed. `TestFirmwareImagesDoNotOverlap` allows both monext windows.

## Consequences

The host holds no bank-line logic. Bank lines cost 6502 cycles, and the memory manager registers are left as the last bank line set them. The free ROM after the shell shrinks by the routine's size. ROM `$E800`–`$EDFF` is no longer free.
