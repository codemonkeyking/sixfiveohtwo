# 31. Kernal PLOT

Date: 2026-12-07

## Status

Accepted

## Context

CHROUT writes at `$24`/`$25`. Programs that want a row and column other than home had to store those bytes themselves. Hello World after a scroll belongs in the middle of the page.

## Decision

PLOT at `$FFED` copies X into `$24` and Y into `$25` when X is 0–79 and Y is 0–23. Out of range leaves the cursor unchanged. It does not write glyph or color RAM.

## Consequences

- `$FFED` is a JMP in `$F800`–`$FFEF`.
- `hello.asm` JSRs PLOT at column 33, row 11 before CHROUT of the greeting.
