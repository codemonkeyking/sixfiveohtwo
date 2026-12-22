# Proposal

## Why

`make`, `cc` and `run` queue command lines with `SYSQUEUE`, but the queue is a Go slice in `internal/monitor` (ADR 0095). The shell asks the host for each next line, so a 6502 system could not run its own build chain without Go. Backlog item 4 (PR 4, row 4 of the native-OS inventory) moves the queue into the machine.

## What Changes

- The queue lives in aux bank 1, in free space beside the shell's stage list, as 16 slots of 80 bytes plus a head and a count. Limits stay: 16 lines, 79 characters, `EFBIG` past either.
- `SYSQUEUE` becomes a 6502 routine in the shell ROM that appends the line at `PATHPTR`. It no longer yields to the host (request 31 is retired). Its address and `include/os.asm` name stay.
- When a program returns, the shell reads `EXITST`: nonzero clears the queue and the byte; zero pops the oldest line into `LINE`/`COUNT` with `DFLAG` set. The host's stage-done request only ends the program and closes redirects.
- Remove `h.queue`, `serviceQueue`, `nextQueued` and `ReqQueue` from `internal/monitor`.
- Update `docs/memory-map.md`, `docs/hardware.md`, the status deck slides, and add ADR 0106 (supersedes the host-side queue decision of ADR 0095).

No change to `make`, `cc`, `run`, or C's `go65_queue(line)`.

## Capabilities

### New Capabilities
<!-- None. -->

### Modified Capabilities
- `os-shell`: the queued-lines requirement says where the queue lives and that the shell, not the host, drains it.

## Impact

`rom/shell.asm`, `include/os.asm` (comment), `internal/monitor/{queue.go,osreq.go,pipeline.go,monitor.go}` and tests, `features/` if queue steps touch host state, `docs/memory-map.md`, `docs/hardware.md`, `docs/deck/slides/{memmap,planes,os,syscalls,hwmap,hwbank,next,glance}.html` plus a republish, `docs/adr/0106-*.md` and its index entries. Bank 1 free space shrinks by 1.3 KiB.
