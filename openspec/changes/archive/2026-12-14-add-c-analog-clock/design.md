# Design

## Context

C programs get hires through `k_graph`, `k_hplot`, `k_hline`, and `k_frame` (`cplot.c`). `HCHAR` (ADR 0073) draws glyph A at `BITX`, Y with `HCHINK`, `HCHBACK`, `HCHFLAG`. The RTC (ADR 0075) is seven bytes after a store to `RTCSNAP`. The kernal has no line or circle routine; `k_foval` is a filled ellipse.

## Goals / Non-Goals

**Goals:** a readable analog clock in C, with all drawing in the program and only the `k_hchar` wrapper added to the runtime.

**Non-Goals:** a new kernal line routine, anti-aliasing, time zones, setting the time, and sound.

## Decisions

- **Integer trig.** A 91-entry table of `sin` scaled to 127 (0 to 90 degrees) with quadrant folding gives `sin`/`cos` for any whole degree. No floating point, and the table is 91 bytes. `x = cx + len * sin(a) / 127`, `y = cy - len * cos(a) / 127`, computed with `k_smul` and `k_sdiv`, or plain `int` math where it fits.
- **Lines by the kernal.** Bresenham moved from the program into a kernal LINE (ADR 0076), called as `k_line`. Hands are at most 70 pixels, so a frame costs a few hundred plots.
- **Pixels are not square.** The bitmap is 320x200 and the shown aspect is not checked; the face is a circle in pixel space (radius 80, so rows 30 to 190 and the digital line fits above in rows 0 to 7 plus a gap). The rim uses 360 table steps of `k_hplot`.
- **Static face on page 2, hands on page 1.** Page 2 (`BANKSEL` 3) holds the rim and ticks once. Each frame `k_bcopy()` lays it over page 1 and the hands and text are drawn on page 1, as `orbits.asm` does. This avoids erasing hands pixel by pixel.
- **Digital line.** `HCHFLAG` bit 7 set with `HCHBACK = 0` paints clear pixels, so the line is repainted without a clear. The text is 19 characters of 8 pixels, 152 pixels wide, so it starts at `x = 84`. A `static char buf[20]` is filled by a small two-digit helper, not `sprintf`, to keep the program small.
- **Frame loop.** Snapshot, compare `RTCSEC` to the last drawn second, and skip drawing when equal. Always `k_frame()`, then exit when `KEYLAT & 0x80`. The host sleeps at BRK, so waiting costs no cycles.
- **Wrapper.** `_k_hchar` follows `_k_hline`: pop `y`, then `x`, set `BITX`, `Y`, call `KHCHAR` with the char in A. The char arrives in A as the fastcall last argument, so it is saved first.

## Risks / Trade-offs

- [Trig table off by one gives crooked hands] → the feature checks the 3, 6, 9, and 12 o'clock hands exactly, and a unit test checks `sin(30) = 64`.
- [Redraw of the hands via `k_bcopy` and `k_hplot` is slow in cc65] → one redraw a second leaves plenty of time.
- [The RTC reads host time, so tests are not repeatable] → the Godog harness sets a fixed host time (as the real-time-clock feature does) before running `clock`.
