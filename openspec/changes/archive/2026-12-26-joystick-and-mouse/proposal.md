# Proposal

## Why

A key press is one event: the machine has no way to know that a key is still held, and none at all to see the mouse. Games steer badly because of it (`swarm` keeps its course until another key), and nothing can be pointed at.

## What Changes

- A joystick and mouse port in the I/O slot `$08E0`, which the hardware design reserved: the directions and fire button that are held, those pressed since they were last acknowledged, the mouse buttons in the same way, and the pointer as a hires pixel and as a text cell.
- In a window the arrow keys and the space bar are the joystick while they are held. Gamepads are left out.
- A program can ask that these keys work only the joystick, so that they do not wait in the keyboard queue.
- Names in `include/kernal.asm`, `include/six.h` and mcc's `six.def`.
- `swarm` flies while an arrow is held. A new example `paint.asm` draws with the mouse.

## Capabilities

### New Capabilities

- `joystick-mouse`: the registers of the port and what drives them on the host.

### Modified Capabilities

None.

## Impact

- `crates/computer` (the device), `crates/window` (key releases, the pointer, focus), `crates/monitor` (reset at the end of a program), `crates/six` (connects them)
- `examples/bin/swarm.c`, `examples/paint.asm`
- ADR 0157, `docs/memory-map.md`, `docs/hardware.md`, `docs/kernal.md`, `docs/c.md`, the README and the slides `memmap`, `hwfind`, `examples`, `glance` and `next`
- No ROM changes.
