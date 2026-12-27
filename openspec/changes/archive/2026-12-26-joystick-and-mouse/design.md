# Design

## Context

winit reports key releases, pointer moves and buttons; `crates/window` drops them. The window has a thread of its own and shares a `Screen` with the run. Without a window there are no releases: a terminal sends characters.

## Goals / Non-Goals

**Goals:** a held state that is right in a frame loop, and no tap lost between two frames.

**Non-Goals:** gamepads (the user chose keys only; a later change can feed the same state), a second joystick, a wheel, an IRQ, a pointer drawn by the machine, kernal routines.

## Decisions

**Registers**, all in slot `$08E0`:

| Address | Name | Holds |
|---|---|---|
| `$08E0` | `JOYSTK` | held: bit 0 up, 1 down, 2 left, 3 right, 4 fire |
| `$08E1` | `JOYHIT` | the same bits, pressed since the last store here |
| `$08E2` | `JOYCTL` | bit 0 (`JOYONLY`): the keys of the stick are not typed |
| `$08E4` | `MOUBTN` | held: bit 0 left, 1 right, 2 middle; bit 7 the pointer is on the picture |
| `$08E5` | `MOUHIT` | the button bits, pressed since the last store here |
| `$08E6`/`$08E7` | `MOUX` | hires column, 0–319 |
| `$08E8` | `MOUY` | hires row, 0–199 |
| `$08E9`, `$08EA` | `MOUCOL`, `MOUROW` | text column and row |

**Ones are pressed**, unlike the ports of a C64, as all other flags of the I/O page work that way. A store acknowledges, as at `TMRSTAT`; loads change nothing, so the monitor can dump the page.

**A load of `MOUX` captures** the place for the other four bytes, as `TMRCNT` does, or a move between two loads gives a place where the pointer never was.

**The state is a shared handle, `Pad`.** The device holds one and gives clones; the window and tests press and move. Rejected: a trait like `StdIo`, as there is nothing to ask the host.

**The pointer is a fraction of the picture**, as both pictures are scaled to the window. The canvas already knows the rectangle. Off the picture the last place stays and bit 7 is clear. A button counts only if it went down on the picture.

**Losing the focus releases everything**, as the window then sees no releases.

**`JOYONLY` ends with the program**, with the timer and the sound, and what was pressed is forgotten.

## Risks / Trade-offs

- [In a terminal nothing is ever held] → documented; programs that want both read `KEYLAT` too, as `swarm` does.
- [A keyboard that cannot report three held keys] → that of the hardware.
