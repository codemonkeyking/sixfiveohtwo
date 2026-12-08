# 32. Kernal RSCROLL

Date: 2026-12-07

## Status

Accepted

## Context

SCROLL at `$FFEA` only moves the page up. A greeting on row 11 cannot walk down to the last line without a matching reverse copy.

## Decision

RSCROLL at `$FFD5` copies rows 0–22 onto 1–23 in both planes from the high end, then fills row 0 with space and packed color `$26`. It does not write `$0B80` or `$DF80`, and it does not change `$24`/`$25`.

## Consequences

- `$FFD5` sits after CHROUT’s JMP, still inside `$F800`–`$FFEF`.
- `hello.asm` JSRs it twelve times after the centered greeting so the line lands on row 23.
