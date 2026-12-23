# Proposal

## Why

Sprites can be flipped but not turned, so a ship that steers needs a hand-drawn picture for each heading. Bank 1 has room for pictures the computer renders itself.

## What Changes

- New kernal entry SPRTURN turns a sprite clockwise by any of 256 angles and stores the result in bank 1 as a finished picture. The sprite is unchanged.
- A turned picture is 24×24 pixels at 4 bits a pixel, 288 bytes. A 16×16 square's diagonal is about 22.6 pixels, so no angle cuts off a corner. (The backlog's 576 bytes assumed a byte a pixel.)
- Bank 1 `$3000`–`$77FF` holds 64 of them: four sprites at 16 headings, for example.
- New kernal entry TRNDRAW draws a turned picture with SPRDRAW's palette rows, flips, see-through color and clipping. It takes the position SPRDRAW would, so a turning sprite keeps its center.
- `include/kernal.asm` and `go65.h` name both, and a new example, `examples/spin.asm`, spins a ship.

A program renders its headings once, then draws them at sprite speed. Rendering is too slow to repeat for many sprites each frame.

Out of scope: scaling, smoothing, turning about another point, turning a picture on the page, and turned pictures as input to SPRTURN.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `sprites`: turned pictures, SPRTURN and TRNDRAW.
- `aux-banks`: bank 1 `$3000`–`$77FF` belongs to turned pictures.
- `kernal-text`: SPRTURN may write that range, and the include file names the entries.
- `c-runtime`: C can turn sprites and draw the result.

## Impact

- `rom/kernal.asm`, `include/kernal.asm`, `include/go65.h`, `lib/go65/sprites.s`, `examples/spin.asm`, `Makefile`, and the free-ROM pins in `rom/free_test.go` (at most 520 of the 1,766 free bytes).
- `docs/kernal.md`, `docs/memory-map.md`, `docs/hardware.md`, `docs/c.md`, README, ADR 0120 and the status deck.
- No new I/O register, memory-manager command or dependency.
