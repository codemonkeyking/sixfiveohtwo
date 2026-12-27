# 157. A joystick and mouse port, driven by the window

Date: 2026-12-26

## Status

Accepted

## Context

A program saw only key presses: nothing told it that a key is still held, or where the mouse is. [hardware.md](../hardware.md) reserved the slot `$08E0` for both.

## Decision

- **Registers at `$08E0`–`$08EA`.** `JOYSTK` has the directions and fire that are held, `JOYHIT` those pressed since the last store to it; `MOUBTN` and `MOUHIT` do the same for three mouse buttons. `MOUX`, `MOUY`, `MOUCOL` and `MOUROW` are the pointer as a hires pixel and as a text cell. Ones are pressed. A store acknowledges, as at `TMRSTAT`, so a dump of the page changes nothing.
- **A load of `MOUX` captures the place** for the bytes after it, as `TMRCNT` does.
- **The arrow keys and the space bar are the joystick**, in a window only. The user decided against gamepads for now, which would need a dependency; one can feed the same state later. A terminal sends characters, not releases, so there the port reads `$00`.
- **`JOYONLY` in `JOYCTL` keeps these keys from being typed.** Without it they do both, and what a game does not read would wait for the shell. It ends with the program, as the timer does.
- **`Pad` is a shared handle**, which the device makes, and the window's thread presses. The device asks nobody, so tests press it themselves. Rejected: a trait like `StdIo`.
- **The canvas gives the place**, as it alone knows where in the window the picture is. A button counts only if it went down on the picture. When the window loses the focus all is released, because it does not hear of releases then.

## Consequences

- `swarm` flies while an arrow is held, and keeps its keys for the terminal. `examples/paint.asm` draws with the mouse.
- No kernal routine was needed, so the ROM keeps its 829 free bytes.
- `crates/window` now depends on `crates/computer`, which it already did through `crates/keyboard`.
- A recording depends on the operator, as it does for keys.
