# Proposal

## Why

Programs can open only `/dev/stdin`, `/dev/stdout` and `/dev/stderr` (ADR 0077). Linux-style code also expects `/dev/null` to discard output, `/dev/zero` for zero bytes, `/dev/tty` for the console, `/dev/rtc` for the time and `/dev/random` for random bytes. The kernal's `RND` and the real-time clock (ADR 0075) already exist but are reachable only through kernal calls and I/O registers. This is PR 8 (D2) of the host-services inventory.

## What Changes

- `/dev` gains `null`, `zero`, `tty`, `rtc` and `random`, listed by `readdir` after the standard streams.
- `null`: reads return 0 bytes; writes are discarded.
- `zero`: reads fill the buffer with `$00`; writes are discarded.
- `tty`: writes always draw on the screen, like `stderr`, and ignore redirection; reads return 0 bytes (a syscall cannot read the keyboard, ADR 0077).
- `rtc`: read-only; a read returns the local time as `YYYY-MM-DD HH:MM:SS` plus LF, captured at open.
- `random`: read-only; each byte comes from the kernal `RND`, which the host runs as it runs COUT for the screen.
- `> /dev/null` and `< /dev/null` are accepted as redirects.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `os-filesystem`: the `/dev` listing and device rules cover the five new devices; redirects accept `/dev/null`.

## Impact

`internal/osfs/dev.go` and its tests, a hook in `internal/monitor` to run `RND`, a Godog scenario, a new ADR, the ADR index, `AGENTS.md`, and the `os`, `syscalls`, `glance` and `next` deck slides. No memory-map or I/O-page change, so `docs/hardware.md` stays as is.
