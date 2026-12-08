# 29. Kernal SCROLL versus host copyRows

Date: 2026-12-07

## Status

Accepted

## Context

Host `copyRows` moves glyph and color planes for JavaScript writers. CHROUT aborted when the cursor row was 24, so a full page could not take another character from 6502 code.

## Decision

Kernal SCROLL at `$FFEA` copies rows 1–23 onto 0–22 in both planes in 6502, then fills row 23 with space and packed color `$26`. CHROUT JSRs it when `$25` is 24, sets the row to 23, then writes. `copyRows` stays for host `text.js`.

## Consequences

- `$FFEA` is a JMP in `$F800`–`$FFEF` and does not touch `$FFFA`–`$FFFF`.
- SCROLL may clobber zero-page scratch `$00`–`$09`.
