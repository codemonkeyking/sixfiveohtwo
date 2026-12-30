# Proposal

## Why

The owner has a model railroad and wants the machine to watch it and answer it with rules. A first version read the messages of one maker's bus on the 6502. On 2026-12-29 the owner moved the decoding and encoding to a device in Rust, so that the 6502 has the interface and the control only, and asked for packets of Digital Command Control (DCC) alone. The same day it became clear that their one connection, a Digitrax PR4, does not deliver packets but messages of LocoNet, and they asked that it can be used.

## What Changes

- A crate, `crates/dcc`, reads and builds DCC packets. It does not know the machine, so that a later project of the owner, an engine in Rust in place of JMRI, can take it.
- Another, `crates/loconet`, reads and builds the messages of LocoNet for the track power, the stop and turnouts, in the same way.
- A device at `$08D0` tells the processor which turnout moved, and that all engines are to stop, and turns commands into packets.
- `six -dcc /dev/...` opens a serial device with a LocoNet, such as the PR4.
- `six -dcc host:port` or `-dcc :port` attaches its line, on which a packet is a line of text such as `81 F8 79`.
- A C program, `tower`, shows turnouts and the power of the track, and has rules in a file, such as `when turnout 12 thrown then turnout 13 closed after 5`. It sends only with `-s`. Space stops everything.

Out of scope: engines, by the owner's wish; sensors, for which DCC has no packets, though LocoNet has messages; the hardware between the track and the line, and the bits of a packet, which belong to it; buses of other makers; the engine that replaces JMRI; and a track plan.

## Capabilities

### New Capabilities

- `dcc-port`: the packets, the registers and the line.
- `railroad-tower`: what `tower` shows, its rules, when it sends, and how it stops.

### Modified Capabilities

- `sound-device`: the slot `$08D0`, which sound had first, is no longer free; stores to it still make no sound.

## Impact

- New: `crates/dcc`, `crates/loconet`, `crates/serial/src/device.rs`, `crates/computer/src/dcc.rs`, `examples/bin/tower.c`, `examples/lib/tower/`, `examples/test/tower_test.c`, `features/tower.feature`, ADR 0201 and 0202
- Changed: `crates/six` (the flag), `crates/serial` (a line to a device), `NOTICE`, `include/kernal.asm`, `six.def`, `docs/six-h.md`, `docs/memory-map.md`, `docs/hardware.md`, `docs/kernal.md`, `docs/c.md`, `README.md`, `AGENTS.md`, and the slides `memmap`, `hwfind`, `examples`, `glance` and `next`
- No change to the ROM, and no new outside dependency
