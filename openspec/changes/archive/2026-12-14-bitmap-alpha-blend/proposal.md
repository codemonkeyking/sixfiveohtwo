# Proposal

## Why

Palette entries are RGBA, but the bitmap renderer ignores what the alpha byte means: it copies it into the picture, so a pixel with alpha under 255 blends with whatever is behind the window, not with anything the program drew. Orbits now keeps Voyager's trail and the Sun on hires page 2, copies them onto page 1 with BCOPY, then draws the planets on page 1. The planets cover the trail, and Voyager's head disappears under a planet at each encounter. If the display honored alpha against the other hires page, a planet at 50% alpha would show the trail through it with no change to how orbits draws.

## What Changes

- **The display blends the shown hires page over the other page by palette alpha.** For each pixel, the other page is composited over opaque black using its own entry's alpha, then the shown page over that using the shown entry's alpha. The picture is always opaque. Alpha 255 shows the shown page unchanged, so a program that leaves every palette alpha at 255 sees what it sees today.
- **Writes to either hires page repaint.** The hidden page now affects the picture, so a store into it, or a memory-manager command that changes it, marks the picture dirty.
- **Orbits draws the six planets at alpha 128.** The Sun, Voyager's trail and the background stay opaque. Because page 2 never holds planets, what a planet pixel blends with is exactly what BCOPY brought in under it: the trail, the Sun, or black.
- **BCOPY stays as it is.** It already hands the copy to the host as a single memory-manager command; the 6502 only sets the registers.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `video-modes`: the bitmap picture is a blend of both hires pages by alpha.
- `display-device`: stores to either hires page notify the device.
- `three-body-orbits`: planets are drawn at half alpha.

## Impact

- `internal/display`: `FormatBitmap` takes the other page and blends; `Device` gets an `Other` page source.
- `internal/computer`: the hidden hires page counts as video for stores and memory-manager commands.
- `examples/orbits.asm`: planet palette alpha `$80`.
- Docs: `docs/memory-map.md`, `docs/kernal.md` (SETPAL alpha), README, ADR 0070, and the status deck slides `planes`, `glance`, `examples` and `next`.
- **Builds on `orbits-voyager-gravity` and `bitmap-copy-orbits-buffer`**, both applied but not archived. Archive them first, in that order.
