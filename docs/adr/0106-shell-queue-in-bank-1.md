# 106. The shell queue lives in text bank 1

Date: 2026-12-21

## Status

Accepted

Supersedes the host-side queue and request 31 of [ADR 0095](0095-make-and-the-shell-queue.md). `SYSSTAT` and the exit-status byte stay as that record describes.

## Context

`make`, `cc` and `run` queue command lines with `SYSQUEUE`. ADR 0095 kept them in a Go slice and had the host hand the oldest one to the shell when a program returned, and drop the slice when `EXITST` was nonzero. A system meant to run its build chain without Go needs that state in the machine.

## Decision

- **The queue is 16 slots of 80 bytes in text bank 1 at `$F000`–`$F4FF`**, with the head slot and the count at `$F500`/`$F501`. Each line is NUL-terminated, so a line is at most 79 characters. The slots sit in bank 1's free space below the hires font (`$F800`) and the stage list (`$FC00`).
- **`SYSQUEUE` (`$D933`) is a 6502 routine, not a host request.** It stashes the line at `PATHPTR` straight into the next slot through the memory manager, and fails with `EFBIG` (carry set, `ERRNO` and `A` = 27) when the queue is full or the line is over 79 characters, leaving the queue unchanged. An empty line queues nothing. It uses only `$50`–`$55`, the scratch the other syscalls already use, and the memory-manager registers.
- **The shell drains the queue.** After a program or pipeline stage ends, the shell reads `EXITST`: nonzero clears the byte and empties the queue. Otherwise, after the last stage, it fetches the oldest slot into `LINE`, sets `COUNT` and sets `DFLAG` to `$80`, so the line is echoed and parsed for `< > |` as before. The shell empties the queue at cold start.
- **Request 31 is retired.** The host's stage-done request (28) now only ends the program and closes redirects; it neither reads `EXITST` nor returns a line. `h.queue`, `serviceQueue`, and `nextQueued` are removed.

## Consequences

- The host holds no queue state; a program that clobbers bank 1 `$F000`–`$F501` can corrupt it, as with the stage list.
- Bank 1's free space shrinks by 1,282 bytes. `docs/memory-map.md`, `docs/hardware.md` and the deck record the range.
- The queue lives in RAM, so a reset clears it.
- The shell ROM grows by a few hundred bytes.
