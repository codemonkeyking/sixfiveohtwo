# 51. Banked 8 bpp bitmap with IIe-style aux RAM

Date: 2026-12-12

## Status

Accepted

Addresses superseded by [ADR 0064](0064-rom-above-d000.md).

The single aux plane and PAGE2-as-window-half are superseded by [ADR 0067](0067-aux-video-banks.md): three aux banks, `BANKSEL` picks the window bank and half, and PAGE2 picks the shown hires page.

## Context

A 320×200 8 bpp plane is 64 000 palette indexes. The 6502 bus is 16 bits. The Apple IIe maps a second 64K chip (aux) through RAMRD/RAMWRT/PAGE2. A 1 bpp plane at `$2000`–`$3F3F` could not hold 256 colors.

## Decision

The computer owns a second `[65536]byte` aux bank. GRAPH mode rasters `aux[y×320+x]` through 256 RGBA slots at `$E000`–`$E3FF`. CPU window `$2000`–`$9FFF` maps 32KiB of that plane; PAGE2 (`$C055`/`$C054`) selects the high half. RAMWRT (`$C005`/`$C004`) and RAMRD (`$C003`/`$C002`) match IIe addresses. `cpu.Load` and `MapStore` implement the mapper. ZP/stack and kernal stay on main. TEXT/GRAPH/BCLS/HPLOT live at `$FFC0`–`$FFC9`; HLINE is `$FFCC` (ADR 0052). (0,0) is top-left.

## Consequences

- SETPAL/GETPAL accept X = 0–255; `$E400` is past the table.
- Monitor yield `$28` overlaps VIDMOD; GRAPH programs should not return through YIELD with `$28` = 1.
- Life may still use main `$2000` in text mode.
