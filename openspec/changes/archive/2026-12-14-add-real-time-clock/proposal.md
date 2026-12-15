## Why

Programs have no wall-clock time. The cycle clock (ADR 0005) counts machine time and kernal WAIT paces by cycles, so a program cannot show the date or time of day. Backlog item 7 asks for a real-time clock device.

## What Changes

- Add a read-only real-time clock in the I/O page at `$D0B0`–`$D0B7`.
- Storing to `$D0B0` captures the host's local date and time as one snapshot; loads of `$D0B1`–`$D0B7` return the captured bytes, so the fields never disagree.
- Add the names to `include/kernal.asm`, an ADR, a test, and an example program that prints the time.
- Remove item 7 from `docs/backlog.md`.

## Capabilities

### New Capabilities
- `real-time-clock`: the snapshot register and the date and time bytes.

### Modified Capabilities
- None.

## Impact

- `internal/computer` (new device file beside `stdio.go`, hook in `bank.go` load and store paths, `IsDevice`), `include/kernal.asm`, `examples/`, `docs/adr/` (0075 and its index), `docs/deck` (`memmap`, `glance`, `next`, `examples` if an example is added), `AGENTS.md` ADR list.
- No change to the CPU, the cycle clock, or WAIT.
