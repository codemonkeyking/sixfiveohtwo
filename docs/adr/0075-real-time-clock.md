# 75. A real-time clock in the I/O page

Date: 2026-12-14

## Status

Accepted

## Context

Programs could count cycles ([ADR 0005](0005-track-instruction-cycles.md)) and pace themselves with kernal WAIT ([ADR 0072](0072-kernal-wait.md)), but none could learn the date or the time of day. A date and time takes several bytes, and the time can change between two loads, so reading the bytes one at a time can mix two instants (23:59:59 then 00:00:00 reads as 00:59:59 or 23:59:00 across midnight).

## Decision

- The I/O page gets a read-only clock at `$D0B0`–`$D0B7`, served by `internal/computer/rtc.go`.
- A store of any value to `RTCSNAP` (`$D0B0`) captures the host's local time once. `$D0B1`–`$D0B7` hold year low, year high, month, day, hour, minute, and second as binary bytes from that capture. Loads of `$D0B0` and, before the first capture, of every register read `$00`. Stores to the fields are ignored.
- The host time comes from `Computer.SetNow`, which defaults to `time.Now`, so tests fix the time.
- `include/kernal.asm` names the registers with `RTC` plus four or more characters ([ADR 0074](0074-kernal-names-four-characters.md)). `examples/bin/date.asm` prints the date and time.

## Consequences

- A program reads a consistent time with one store and seven loads.
- A program that skips the store reads zeros.
- No seconds below one, no leap second (Go reports second 59), no time zone other than host local, and no way to set the clock.
- The cycle clock and WAIT are unchanged, so paced programs stay deterministic.
