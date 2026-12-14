# Design

## Context

`display.FormatBitmap(text, hires)` turns the shown hires bank into a 320×200 `image.RGBA` through the text bank's palette, copying each entry's four bytes as they are. `image.RGBA` is premultiplied, so an entry with alpha under 255 does not blend correctly, and Fyne composites that image over the window background. Nothing a program draws is ever blended. `Device.Shown` supplies the bank, and `computer.VideoBank` and `touchesVideo` treat only the shown hires bank as video.

## Goals / Non-Goals

**Goals:**
- Alpha in the palette blends the shown page over the other page.
- Orbits' planets see-through at 50% with no change to its drawing order.
- No visible change for any program that leaves palette alpha at 255.

**Non-Goals:**
- Blending the hires picture over text, or any alpha in text mode.
- Per-pixel alpha beyond the 256-entry palette, or other blend modes (add, multiply).
- Changing BCOPY. It already hands the copy to the host as one memory-manager command; the 6502 only sets registers, and that stays.

## Decisions

1. **The shown page is the top layer, the other page the bottom.** Layering follows PAGE2: with PAGE2 off, page 1 is on top. This reuses the existing page-flip meaning and needs no new register.
   - **Rejected: a dedicated overlay layer.** It needs a third surface and a way to address it.
   - **Rejected: blending at draw time in the 6502.** Reading the pixel below each planet pixel and choosing from precomputed mix slots costs cycles and palette slots, and only blends correctly over black and green.
2. **The bottom page is composited over opaque black with its own alpha, the top over that.** The result is always opaque, which also fixes the window compositing: the host stops handing Fyne a translucent image. Per channel: `(top·a + under·(255 − a) + 127) / 255`. Alpha 255 is the identity and 0 shows the bottom, so default palettes behave as before. A bottom entry at alpha 128 appears half-bright against black, which is the only sensible meaning for it.
3. **Orbits works because page 2 never holds planets.** Page 1 gets the Sun and trail from BCOPY, then the planets. Under each planet pixel, page 2 still holds the trail, the Sun, or index 0, so the blend is "half planet, half trail" with no extra drawing. Index 0 stays opaque black, so a planet over empty space shows half-bright.
4. **Both hires pages count as video.** A store into the hidden page, a memory-manager command that writes either page, and `VideoBank` now all mark the picture dirty. Double-buffering programs repaint once more per frame than before; repaint is already limited to yield points, so the cost is a second pass over 64,000 bytes at most.
5. **Fast path.** Pixels whose top alpha is 255 skip the bottom lookup. The full blend runs only where alpha is under 255, so opaque programs cost the same.
6. **Plumbing.** `FormatBitmap(text, shown, other)`; `Device` gets `Other func() *[65536]byte` set by the computer (`m.Bank(5 − m.ShownBank())`). A nil `other` blends over black.
7. **ADR 0070** records the layering rule, with `docs/memory-map.md` and `docs/kernal.md` (SETPAL's alpha byte now matters) updated.

## Risks / Trade-offs

- **[Programs with alpha under 255 in a bitmap palette]** None of the examples do (all `.byte` palette tables end in 255, and the default palette is opaque). Such a program would now see the other page through it; that is the feature.
- **[Dim planets]** At 50% over black a planet is half as bright as its palette color. Orbits' planet colors may want a brightness boost afterward; that is a palette tweak, not a change to the blend.
- **[Extra repaints]** Hidden-page stores now repaint. If that shows up as slowdown in a window, repaint can be limited to when any shown pixel has alpha under 255.
- **[Bottom alpha is easy to misread]** The other page's own alpha is applied against black, not against the window. Documented in the spec and ADR.
