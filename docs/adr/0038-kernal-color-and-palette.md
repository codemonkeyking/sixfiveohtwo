# 38. Kernal color and palette slots

Date: 2026-12-08

## Status

Accepted

## Context

Packed color lives at `$26`. Sixteen RGBA slots live at `$E000`–`$E03F`. Programs stored both by hand. ADR 0025 kept the kernal from writing the palette; ADR 0024 already allowed later kernal routines to poke it.

## Decision

SETCOL at `$FFD8` stores A in `$26`. GETCOL at `$FFDB` loads `$26` into A. SETPAL at `$FFDE` copies four bytes from `$0A`/`$0B` into `$E000 + (X × 4)` when X is 0–15. GETPAL at `$FFE1` copies that slot out. X ≥ 16 is a no-op. Host `initPalette` remains the boot default.

## Consequences

- `$FFD8`–`$FFE3` are JMP stubs in `$F800`–`$FFEF`.
- SETPAL may write `$E000`–`$E03F`. It must not write `$E040` or `$FFFA`–`$FFFF`.
- ADR 0025’s “palette `$E000` is unchanged” no longer holds for SETPAL.
