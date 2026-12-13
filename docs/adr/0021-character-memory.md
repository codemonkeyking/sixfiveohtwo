# 21. Packed 80×24 character memory

Date: 2026-12-07

## Status

Superseded by ADR 0023 for layout (split glyph and color planes). Color-byte meaning is ADR 0022 as revised by 0023.

Addresses superseded by [ADR 0064](0064-rom-above-d000.md).

## Context

A later display driver needs a place in the 64KiB map for an 80×24 text screen with extended ASCII glyphs and 256 colors. Apple IIe 80-column text is split across MAIN and AUX with a non-linear store. C64 uses 40×25 linear screen RAM plus a separate color RAM. This simulator has one flat `Uint8Array` and no graphics hardware. GO examples conventionally start at `$0800`.

## Decision

The text page is `$0400`–`$12FF` (Apple/C64 page-1 base). Each cell is two packed bytes: glyph then color index. Address of row `r` column `c` is `$0400 + ((r × 80) + c) × 2`. Host helpers in `text.js` poke cells and copy or fill ranges; row copy uses `Uint8Array.copyWithin` so overlapping scrolls stay one operation. `cpu.js` does not import `text.js`. LORES, HIRES, fonts, RGB palettes, and a renderer are out of scope. Text-aware programs load at `$1300` because `$0800` sits inside this 80-column page.

## Consequences

- A display driver can read a linear 3840-byte buffer.
- Existing `$0800` GO samples remain valid RAM and would show as glyphs if a driver is attached.
- Monitor commands are unchanged.
