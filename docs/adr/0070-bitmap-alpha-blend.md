# 70. The shown hires page is blended over the other page by palette alpha

Date: 2026-12-14

## Status

Accepted

## Context

Palette entries are 256 × RGBA (ADR 0024), but the bitmap renderer copied the four bytes into an `image.RGBA` as they were. That type is premultiplied, so an entry with alpha under 255 was wrong, and it blended with the window behind the picture, not with anything the program drew. Orbits keeps the Sun and Voyager's trail on hires page 2, copies them onto page 1 with BCOPY (ADR 0069), and draws the planets on top, so a planet hid the trail under it.

## Decision

- **The shown hires page is the top layer and the other page the bottom.** For each pixel the other page's entry is composited over opaque black with its own alpha, then the shown page's entry over that with the shown entry's alpha `a`: per channel `(top·a + under·(255 − a) + 127) / 255`. The picture is always opaque.
- **Alpha 255 is the identity,** so a program that leaves every palette alpha at 255 sees only the shown page, as before. Alpha 0 shows the other page.
- **Either hires page repaints the picture,** because the hidden page can show through. A store into it, or a memory-manager command that writes either page, marks the picture dirty.
- **Plumbing:** `display.FormatBitmap(text, shown, other)`, `Device.Other`, and `Computer.Other()`, the hires bank PAGE2 does not show. A nil other page counts as black.
- **Orbits draws the planets at alpha 128.** Page 2 never holds planets, so under each planet pixel it still has the trail, the Sun, or index 0, and the blend is half planet, half that.

## Consequences

- A planet drawn over black is half as bright as its palette color.
- A program that sets a bitmap palette entry's alpha below 255 now sees the other page through it. No example did.
- Double-buffering programs repaint once more per frame than before, still only at yield points.
- Layering follows PAGE2, so flipping pages swaps which one is on top.
- Text mode ignores alpha, as before.
