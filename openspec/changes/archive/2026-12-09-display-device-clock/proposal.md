# Proposal

## Why

`go65` paints the terminal by polling (`showPage`) and delaying (`framePause`) after each `BRK`. Screen RAM is just bytes in the 64KiB array, so the display does not know when glyphs change, and instruction `CYC` is not wall time. A memory-mapped display device and a paced clock let STA into screen memory update the picture, and let 1 MHz-class timing replace the 50 ms sleep.

## What Changes

- Instruction stores into mapped video RAM notify a display device, which marks dirty and repaints the host screen. `go65` MUST NOT call `showPage` on `BRK`.
- A host clock maps accumulated instruction cycles to wall time at a configurable rate. Default is about 1.023 MHz (Apple IIe-class). Operators can slow or speed that rate. `framePause` goes away.
- **BREAKING** (launch only): TTY `.asm` runs are paced by the clock and painted by the device, not by a fixed 50 ms `BRK` slideshow.

## Capabilities

### New Capabilities

- `display-device`: a driver over glyph, color, and palette RAM that repaints when those addresses are written.
- `cpu-clock`: wall-clock pacing from the existing cycle total, with a settable Hz.

### Modified Capabilities

- `go-host`: `go65` attaches the display device and clock; no `showPage` / `framePause` loop.

## Impact

`internal/cpu` store path (ADR for the public write hook), `internal/computer` wiring, `internal/display` or a device package, `cmd/go65` flags (e.g. `-hz`), tests. Opcode semantics and `CYC=` stay. `./examples` framed demos can keep their own loop until a follow-up.
