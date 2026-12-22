# Proposal

## Why

`/dev/tty` reads return 0 bytes because a syscall cannot reach the keyboard (ADR 0077, ADR 0111). A `/bin` program that reads `/dev/tty` through `SYSOPEN`/`SYSREAD` should get the keys the user types.

## What Changes

- `SYSREAD` on `/dev/tty` returns typed keys from the keyboard device instead of 0 bytes.
- `osfs.FS` gets a `Key` hook, like `Screen`, that the host adapter wires to the keyboard.
- Writes to `/dev/tty` stay as they are.
- New ADR 0112; ADR 0077 and 0111 notes updated; `docs/os.md` and the `os`/`syscalls` slides updated.

## Capabilities

### New Capabilities
None.

### Modified Capabilities
- `os-filesystem`: reading `/dev/tty` returns keys.

## Impact

`internal/osfs/dev.go`, `internal/monitor` (wires the hook), `docs/os.md`, ADR index, deck slides. No memory-map or I/O register change.
