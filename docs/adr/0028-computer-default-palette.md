# 28. Computer owns the default RGBA palette

Date: 2026-12-07

## Status

Accepted

Addresses superseded by [ADR 0064](0064-rom-above-d000.md).

## Context

Color slots 0–15 live in the `$D800` plane. RGB for those slots lives at `$E000`. Examples were calling `initPalette` so the host display was not black. That table is video firmware, not a user program. Later kernal entry points should be able to rewrite it.

## Decision

`createComputer` loads the CGA-like default into `$E000`–`$E03F` before assembling kernal. `createCpu` still leaves that range zero. Programs keep storing nibble indices only. Future kernal routines may STA into the table; CHROUT does not.

## Consequences

- `examples/lorem.js` does not call `initPalette`.
- Isolated `text.js` / `display.js` tests that use `createCpu` still call `initPalette` when they need RGB.
