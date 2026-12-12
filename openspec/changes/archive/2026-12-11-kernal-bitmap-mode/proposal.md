# Proposal

## Why

The host already names a bitmap mode, but 1 bpp only yields two colors. An 8 bpp 320×200 plane is 64 000 bytes of palette indexes — more than one 64KiB map can hold beside kernal, programs, and text. A second RAM bank, switched the way the Apple IIe switches main/aux, gives that plane without moving firmware.

## What Changes

- **Second 64KiB bank (aux)** holds the 320×200 8 bpp framebuffer (byte = palette index 0–255). The CRT in GRAPH mode reads this bank only. Main 64KiB keeps glyphs, programs, kernal, and the palette.
- **256-color palette** at `$E000`–`$E3FF` on main (1024 bytes, 256×RGBA). SETPAL/GETPAL accept X=`$00`–`$FF`. First 16 slots stay the text colors.
- **Apple IIe–style soft switches** on `$C000`: RAMWRT/RAMRD select which bank `$2000`–`$9FFF` refers to; PAGE2 selects which 32KiB half of the 64 000-byte plane sits in that window. ZP/stack stay on main (IIe ALTZP stays off). `$C000`–`$C00F` are always switches, never pixels. Kernal `$F000`–`$FFEF` is always main.
- **Origin:** (0,0) top-left, X right, Y down (Apple HGR). HPLOT: `$12`/`$13` = X, Y = row, A = color index. BCLS fills the aux plane with `$00`.
- Kernal TEXT `$FFC0` / GRAPH `$FFC3` still use `$28`. Display rasters aux through the 256-entry table. Drop the 1 bpp `$2000`–`$3F3F` contract.
- Docs, ADR 0051 (banked 8 bpp), `cpu.Load` so RAMRD can see aux, example `dots.asm`. Mixed text+bitmap is out of scope.

## Capabilities

### New Capabilities

- `kernal-bitmap`: TEXT/GRAPH/BCLS/HPLOT, aux plane, IIe-style RAMRD/RAMWRT/PAGE2, Apple origin.

### Modified Capabilities

- `video-modes`: Bitmap is 320×200 8 bpp on the aux bank, 256-entry `$E000` table.
- `display-device`: Aux-window stores and `$28` dirty the picture; paint follows `$28`.
- `text-window`: Bitmap mode shows 320×200 palette indexes from aux.
- `kernal-text`: Include names bitmap entries and switches; SETPAL/GETPAL 256 slots; palette through `$E3FF`.
- `project-readme`: README names GRAPH, the aux plane, and 8 bpp.

## Impact

`rom/kernal.asm`, `include/kernal.asm`, `internal/cpu` (`Load` + mapper-friendly stores), `internal/computer` (aux `[65536]byte`, soft switches), `internal/video`, `internal/display` (+ window), docs, ADR 0051, tests, `examples/dots.asm`. **BREAKING** vs the documented 1 bpp `$2000`–`$3F3F` contract and vs SETPAL stopping at `$E040`. No new Go module.
