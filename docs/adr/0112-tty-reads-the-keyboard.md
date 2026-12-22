# 112. /dev/tty reads the keyboard

Date: 2026-12-22

## Status

Accepted

## Context

ADR 0077 left reading the keyboard from a syscall unsupported, and ADR 0111 made `/dev/tty` read 0 bytes for that reason. A program that wants typed keys had to call `RDKEY`, which `SYSREAD` cannot replace.

## Decision

- `osfs.FS` gets a `Key func(wait bool) (byte, bool)` hook, like `Screen` and `Random`. `osfs` does not import the keyboard.
- `SYSREAD` on `/dev/tty` waits for one key, then takes the keys already ready until the buffer is full. Return is `$0D`. Ctrl+C, the end of input, or a nil hook returns 0 bytes. There is no echo.
- The monitor host wires `Key` to its queued keys, its key poll, and the session's wait function. Redirected input does not affect `/dev/tty`.
- No new syscall, I/O register or memory-map change.

## Consequences

- A `/bin` program can read typed keys with ordinary `open` and `read` on `/dev/tty`.
- A read blocks until a key arrives; only Ctrl+C or the end of input interrupts it.
- Test hosts that pump without a waiter (`Host.Type`) return 0 bytes when no key is queued, so scenarios queue the keys with the command.
