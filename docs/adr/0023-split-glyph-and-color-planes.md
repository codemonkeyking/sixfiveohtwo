# 23. Split glyph and color planes

Date: 2026-12-07

## Status

Accepted

Addresses superseded by [ADR 0064](0064-rom-above-d000.md).

## Context

Packed `[glyph][color]` cells at `$0400`–`$12FF` made a row 160 bytes and put screen memory through `$12FF`. C64 screen RAM is a glyph plane at `$0400` with color RAM at `$D800`. Apple IIe text page 1 also starts at `$0400` (40-column holes; 80-column is MAIN/AUX, not a color table). `$0400`–`$0B7F` is exactly 80×24 glyphs (1920 bytes). Packed cells were unfriendly to both: `$0401` is a color, not the next character, and `$0800` GO samples sat inside a mixed buffer.

## Decision

Store glyphs in `$0400`–`$0B7F` and colors in `$D800`–`$DF7F`, same index in both planes. Color bytes stay `(foreground << 4) | background`. `copyRows` uses two `copyWithin` calls of 80 bytes per row. Text-aware programs load at `$0C00`. `$0800` remains inside glyph RAM. No Apple AUX map and no C64 40×25 size.

## Consequences

- Consecutive glyphs are consecutive addresses, like screen RAM.
- Color RAM sits in the C64 `$D800` region, not in Apple I/O at `$C000`.
- ADR 0021 packed layout and ADR 0022 “two-byte cells” are superseded; nibble packing from 0022 remains.
- Host helpers must not write `$0B80` or `$DF80`.
