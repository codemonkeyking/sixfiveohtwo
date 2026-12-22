# 111. More /dev entries: null, zero, tty, rtc and random

Date: 2026-12-22

## Status

Accepted

## Context

`/dev` held only the standard streams (ADR 0077). Programs also expect `/dev/null` to discard output, `/dev/zero` for zero bytes, `/dev/tty` for the console, `/dev/rtc` for the time and `/dev/random` for random bytes. The kernal `RND` and the real-time clock (ADR 0075) existed only as kernal calls and I/O registers.

## Decision

- `osfs` lists `null`, `zero`, `tty`, `rtc` and `random` after the three streams, in the same virtual `/dev`. No I/O register or memory-map change.
- `null` reads 0 bytes and discards writes. `zero` fills reads with `$00` and discards writes. `tty` writes to the screen even under redirection, like `stderr`; reads return 0 bytes because a syscall cannot read the keyboard.
- `rtc` is read-only: the local time as `YYYY-MM-DD HH:MM:SS` and LF, captured at open from `FS.Now` (default `time.Now`). Text, not binary, so `cat /dev/rtc` works.
- `random` is read-only: each byte comes from `FS.Random`, which the monitor host sets to run the kernal `RND` and restore registers, PC and flags, as `Screen` does for COUT. Without the hook a read fails with `EIO`.
- Opening `rtc` or `random` for write fails with `EACCES`.
- `> /dev/null` discards output and `< /dev/null` gives empty input. Redirects to or from the other new devices fail with `EACCES`.

## Consequences

- A program can discard output, read zeros, print to the console and read the time or random bytes with ordinary `open`, `read`, `write` and `close`.
- Large `random` reads run `RND` per byte on the host, so they cost more than a direct loop.
- `/dev/tty` could not return keys until a keyboard read existed; ADR 0112 adds it.
- A program still has four handles, so it cannot hold all eight devices open at once.
