# Proposal

## Why

`vi` has no mouse, the port has no wheel, and the joystick can only be the keyboard.

## What Changes

- Registers `MOUWHL` and `MOUCTL`: the wheel, and a mouse that types a key.
- In `vi` a click places the cursor and the wheel scrolls.
- On macOS a gamepad works the joystick, through the new dependency `gilrs`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `joystick-mouse`: the two registers, and gamepads.
- `asm-editor`: the mouse.

## Impact

- `crates/computer`, `crates/window`, `crates/bundle` (licenses), `examples/bin/vi.asm`, `include/kernal.asm`, `six.h`, `docs/hardware.md`, ADR 0188
