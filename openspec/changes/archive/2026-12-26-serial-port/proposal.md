# Proposal

## Why

A program can talk to its operator and to files, but to nothing outside. A serial line is what machines of this kind had for that, and it can carry a program's input and output to another terminal.

## What Changes

- A serial chip after the 6551 in the I/O slot `$08F0`, which the hardware design reserved.
- `six -serial host:port` connects it to a TCP address, and `-serial :port` waits for a caller on this computer. Without the option nothing is attached, so no program can reach the network by itself.
- `/dev/serial`, as a file and as the target of `<` and `>`.
- `/bin/term`, a small terminal program.

## Capabilities

### New Capabilities

- `serial-port`: the chip, the option, the device file and `term`.

### Modified Capabilities

- `os-filesystem`: `/dev` lists `serial`.

## Impact

- A new crate `crates/serial` (TCP), `crates/computer`, `crates/osfs`, `crates/monitor`, `crates/six`; no new dependency
- `include/kernal.asm`, `six.def`, `examples/bin/term.asm`
- ADR 0160, `docs/memory-map.md`, `docs/hardware.md`, `docs/kernal.md`, `docs/os.md`, the README and the slides `memmap`, `hwfind`, `glance` and `next`
- No ROM changes.
