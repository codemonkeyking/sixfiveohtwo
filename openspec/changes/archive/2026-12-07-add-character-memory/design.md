# Design

## Context

See proposal.md Why. Memory is one 64KiB `Uint8Array`. Apple IIe 80-column text is split across MAIN/AUX with a non-linear store. C64 uses linear 40×25 screen RAM plus a separate color RAM. Tests and GO examples conventionally start at `$0800`. Coverage includes `cpu.js`, `cpu/*`, and `index.js`, not a new helper module.

## Goals / Non-Goals

**Goals:**
- Packed linear cells so a row is 160 contiguous bytes
- Host copy/fill that uses one `copyWithin` / `fill` on `cpu.memory`
- Module boundary: `text.js` does not import the monitor; `cpu.js` does not import `text.js`

**Non-Goals:**
- Rendering, fonts, or a 256-color RGB table
- 40-column, LORES, HIRES, or AUX memory
- Monitor commands dedicated to the text page
- Changing `createCpu` to clear the page to spaces

## Decisions

### Packed glyph then color, not two planes

Each cell is `[glyph, color]` so moving a rectangle is one span. Alternative: C64-style screen + color arrays — two copies per scroll. Alternative: Apple interleaved 80-col — unusable for a tight 6502 loop or `copyWithin`.

### Base `$0400`, 80×24, 3840 bytes

Matches Apple/C64 page-1. Size is `80 × 24 × 2`. Alternative: `$C000` to keep `$0800` free — rejected; this machine has no `$C000` I/O, but the user asked for the familiar text base. Text-aware code loads at `$1300`.

### `copyRows` uses `copyWithin`

`dest = TEXT + destRow * 160`, `src = TEXT + srcRow * 160`, length `n * 160`. `copyWithin` is overlap-safe (scroll). Fill writes repeating glyph/color with a small loop or a pre-sized pattern; do not invent a 3840-byte palette. Validate row/col/`n` before any write.

### ADR 0021

Records packed linear cells, `$0400`–`$12FF`, and no graphics modes.

## Risks / Trade-offs

- [`$0800` GO samples appear on a later display] → README says text-aware programs start at `$1300`; tests keep `$0800` as RAM.
- [Out-of-range copy corrupts stack or ZP] → Reject before `copyWithin`.
- [Coverage does not include `text.js`] → Unit tests still pin helpers; do not expand coverage includes unless needed.

## Migration Plan

Ship with `npm test`, lint, BDD, and audit. Rollback is the previous `main`.

## Open Questions

None.
