# 95. make, a shell command queue, and exit status

Date: 2026-12-19

## Status

Accepted

The host-side queue and request 31 are superseded by [ADR 0106](0106-shell-queue-in-bank-1.md).

## Context

Building a C program inside the machine took two commands, `cpp x.c > x.i` and `mcc x.i`, typed again after every edit. A `make` needs three things the OS lacked. A program could not run another, because `exec` loads over the caller ([ADR 0065](0065-lightweight-os.md)). The file system reported no times. And programs had no exit status, so nothing could tell that `cpp` or `mcc` had printed an error and returned.

## Decision

- **`make` is a mini-C program**, `examples/bin/make.c`, built by cc65 like `cpp`. It reads `Makefile` (or `-f file`) rules of `target: prerequisites` with tab-indented commands, and `%` pattern rules with `$@` and `$<`. A rule with no commands takes them from a matching pattern rule. A target is stale when it is missing, a prerequisite was queued for a rebuild, or a prerequisite's time is greater. Equal times are current.
- **`SYSSTAT` at `$DA30`**, request 30: takes `PATHPTR`, sets `SIZE` and `DFLAG`, and leaves the modification time in seconds as four bytes at `IOBUF`. `/dev` reports time 0. C sees it as `go65_stat(path, buf)`.
- **`SYSQUEUE` at `$DA33`**, request 31: appends the line at `PATHPTR` to a host-side queue of 16 lines of at most 79 characters (`EFBIG` past either limit). When a program returns, the host hands the oldest line to the shell as if typed: `LINE` and `COUNT` hold it, and `DFLAG` is nonzero, so the shell echoes it and runs its normal `< > |` handling. Echoing first keeps the text out of a `>` file. C sees it as `go65_queue(line)`.
- **Exit status is the byte at `EXITST` (`$AD`).** The shell zeroes it before it calls a program. `exit(n)` stores `n` in it, and in cc65 programs a return from `main` does too; mini-C ignores `main`'s value. The shell sets it to 1 when it reports an error itself (command not found, a bad redirect). At each prompt the host reads it; a nonzero value discards the queue and the host clears the byte.
- Zero page `$AD` was the one free byte in `$A0`–`$AF`; it is now taken.

## Consequences

- `make` returns before any command runs, so it cannot see their results; a command that edits a prerequisite shows only on the next `make`.
- Whole-second times can hide an edit made right after a build.
- A pipeline stage that exits nonzero still runs the later stages; only the queue stops.
- The queue holds at most 16 lines, so one `make` cannot chain more rules than that.
- Mini-C programs that return a nonzero value from `main` do not stop the queue; they must call `exit`.
