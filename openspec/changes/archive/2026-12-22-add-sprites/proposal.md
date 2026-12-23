# Proposal

## Why

Hires programs have no sprites. A program can copy a rectangle with a see-through color through the memory manager, but it must set up to eleven registers, find its own storage, and clip at the page edge itself. At one byte a pixel, each 16×16 picture also takes 256 bytes, and needs another copy for each color scheme or direction.

## What Changes

- A sprite is 16×16 pixels at 4 bits a pixel, 128 bytes. Bank 1 `$2000`–`$2FFF` holds 32 of them, numbered 0–31.
- A new memory-manager command, `$09`, copies a rectangle of packed 4-bit pixels to 8-bit ones. A new register, `MMPAL` (`$0866`), picks one of 16 palette rows of 16 colors, and the reading direction. Color 0 is see-through.
- New kernal entries:
  - SPRPUT writes a whole sprite from main memory.
  - SPRPLOT writes one pixel of a sprite.
  - SPRDRAW draws a sprite on a hires page in a chosen palette row, flipped if asked, and clipped at every edge.
- `include/kernal.asm` and `go65.h` name them, and a new example moves sprites over a background.

The hires pages stay at 8 bits a pixel.

Out of scope: rotation (a backlog item that builds on this), scaling, other sizes and depths, collision checks, saving what is under a sprite (BCOPY from the other page restores it), and sprites that the display overlays by itself.

## Capabilities

### New Capabilities

- `sprites`: sprite storage in bank 1, writing sprites, and drawing them on a hires page.

### Modified Capabilities

- `memory-manager`: command `$09` and register `MMPAL`.
- `kernal-text`: the kernal's address range gains the sprite entries, the kernal may write the sprite range of bank 1, and the include file names the entries.
- `aux-banks`: bank 1 `$2000`–`$2FFF` belongs to sprites.
- `c-runtime`: C can write and draw sprites.

## Impact

- `internal/computer/mm.go`, `rom/kernal.asm`, `include/kernal.asm`, `include/go65.h`, a new `lib/go65/sprites.s`, `examples/sprites.asm`, and the free-ROM pins in `rom/free_test.go` (at most 400 of the 2,151 free bytes).
- `docs/kernal.md`, `docs/memory-map.md`, `docs/hardware.md`, `docs/c.md`, README, ADR 0119 and the status deck.
- One new I/O register and one new memory-manager command. No new dependency.
