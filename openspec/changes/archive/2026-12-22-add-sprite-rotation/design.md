# Design

## Context

See proposal.md for motivation. What shapes the approach:

- Command `$09` draws packed pixels of any width, so a turned picture can be drawn like a sprite.
- The kernal reaches the banks only through the memory manager and never changes the soft switches or `BANKSEL`.
- The sprite routines fill `$EC7F`–`$EDF6`, directly under their jump table. Below them `$E9C2`–`$EC7E` (701 bytes) is free. All ROM has 1,766 free bytes.
- Bank 1 is free at `$1700`–`$1FFF` and `$3000`–`$EFFF`.
- The sprite entries may change only `$00`–`$09` in zero page.

## Goals / Non-Goals

**Goals:** right angles that copy pixels exactly; drawing a turned picture at about the cost of a sprite.

**Non-Goals:** turning in real time for many sprites; a heading cache kept by the kernal.

## Decisions

### Render once in 6502 code

SPRTURN walks the 24×24 result and looks up the sprite pixel under each one. That measures at most 83,547 cycles, about five frames, so 16 headings take a little over a second. A program does this at start, or one heading at a time.

A memory-manager command that steps through the source at an angle would be nearly free in the simulator. It needs two 16-bit accumulators, four step registers and a range check in hardware, plus new I/O registers. Stored pictures make that unnecessary, and it can still be added behind the same entry.

### Walk the result, not the sprite

Moving each sprite pixel to its new place leaves holes. Looking back from each result pixel fills every one. Going one column right adds (2C, −2S) to the sprite position and one row down adds (2S, 2C), so there is no multiplication per pixel. In units of 1/512 pixel the largest offset from the center is 8,326, so 16 signed bits are enough, and "inside the sprite" is one unsigned compare of each high byte with 32.

### 256 angles, a 62-byte sine table

A one-byte angle wraps by itself. Sines × 256 round to at most 255 up to angle 61 and to 256 from 62 to 64, so the quarter table holds angles 0–61 as bytes and code supplies 256 above that. The exact 256 is what makes right angles exact.

### 24×24 packed, 64 pictures at `$3000`

At 4 bits a picture takes 288 bytes and keeps its choice of palette row. The offset p × 288 is p × 256 + p × 32, which is shifts and one add. 64 pictures end at `$77FF`, so with `BANKSEL` `$01` a program can also see them all through the window. `$7800`–`$EFFF` stays free.

A 16×16 result would let SPRDRAW draw it, but cuts corners at every angle that is not a right one.

### Memory manager for each pixel

SPRTURN fetches each source byte and stashes each finished pair of pixels through the memory manager. The window would save cycles, but the kernal would have to change and restore the switches, and an interrupt handler would see them changed. A buffer in main memory would take RAM from programs.

SPRTURN needs more than ten bytes of state. The rest goes in the memory-manager registers that moving one byte leaves idle (`MMDST`, `MMROWS`, the strides, `MMKEY`, `MMPAL`), which read back what was stored. Saving and restoring borrowed zero page on the stack took more ROM, and an interrupt handler would have seen it changed.

### One body for SPRDRAW and TRNDRAW

SPRDRAW's clipping has 16 and 15 built in. The size becomes a variable in `$08`/`$09`, which it does not use now, and TRNDRAW enters with 24 and the position moved by −4. A second copy would cost about 250 bytes. SPRDRAW goes from 329 to 446 cycles and must keep its 600-cycle limit; its present tests guard it.

With the shift, Y values 237–255 are rows −19 to −1 and 0–203 are themselves. The rest draw nothing.

### Entries `$EDF4` and `$EDF1`

The table grows downward as ADR 0119 planned, and the routines move down to make room. The published sprite entries keep their addresses.

## Risks / Trade-offs

- [Nearest-pixel turning makes thin lines ragged] → say so in `docs/kernal.md`; a program can touch up a picture through the window or the memory manager.
- [Flips happen after the turn, so a mirrored picture turns the other way] → document it at the entry.
- [SPRTURN blocks for about five frames] → interrupts stay on; document the time, and render at start in the example.
- [An interrupt handler that uses the memory manager breaks SPRTURN, as it does the other kernal entries] → say so in `docs/kernal.md`.
- [A program already keeps data in bank 1 `$3000`–`$77FF`] → nothing in the repository does; ADR 0120 and `docs/memory-map.md` record the range.
- [ROM shrinks by up to 520 bytes] → the pins in `rom/free_test.go` drop by exactly the bytes used.
