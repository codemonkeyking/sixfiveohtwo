# 22. Foreground and background color nibbles

Date: 2026-12-07

## Status

Superseded by ADR 0023 for two-byte packed cells. Nibble packing of the color byte remains.

## Context

ADR 0021 stored a 256-entry color index in the cell’s second byte. Writing readable text needs a background as well as a foreground. Growing the cell to three bytes (256 fg × 256 bg) would move the page past `$12FF` and make a row 240 bytes to copy.

## Decision

Keep two-byte cells at `$0400`–`$12FF`. The color byte is `(foreground << 4) | background` with each nibble 0–15. `text.js` packs that for `writeString`. `display.js` maps the 16+16 values to ANSI SGR. A third cell byte and truecolor remain out of scope. The hex monitor still does not render the page; `examples/lorem.js` prints `formatTextPage`.

## Consequences

- Row copy stays 160 bytes.
- Programs that treated the color byte as a 256-color index now get 16 fg × 16 bg.
- ADR 0021’s color-index wording is superseded; base address and cell size stand.
