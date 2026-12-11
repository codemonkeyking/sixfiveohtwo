# 50. Kernal WRAP word-wraps a text block

Date: 2026-12-11

## Status

Accepted

## Context

CHROUT writes one glyph and wraps at column 80 onto column 0. `$0A` is a glyph. Programs that print paragraphs need a left margin and a last column, with wrap on spaces. The jump table already uses `$FFD2`–`$FFEF`.

## Decision

WRAP lives at `$FFCF` (`JMP` to a body in `$F800`+). The caller stores a NUL-terminated string pointer at `$0E`/`$0F`, start column in X, start row in Y, and last column in A (`$00` means 79). `$0A` starts a new line at the original start column. Spaces are wrap points; wrap resumes at that start column. A word longer than the line is split at the last column. `$0D` stays a glyph.

## Consequences

- `include/kernal.asm` names `KWRAP`, `TXTPTR`, and `TXTPTRH`.
- New kernal stubs go in the `$FFCF`–`$FFD1` hole or another free three-byte slot below `$FFF0`.
- WRAP clobbers scratch `$00`–`$09` (it calls CHROUT).
