# Memory map

The processor owns one 64KiB `Uint8Array`. Every address is 16-bit and wraps. Glyphs live at `$0400`–`$0B7F` (80×24). Per-cell color indices live at `$D800`–`$DF7F`. Sixteen RGBA palette entries live at `$E000`–`$E03F`. Host helpers must not write `$0B80`, `$DF80`, or `$E040`. Bitmap mode (Go host) uses `$2000`–`$3F3F` as a 320×200 1bpp plane; text mode remains the 80×24 glyph and color planes.

```
$0000 ─┬─ $00FF   zero page (palette pointer `$0A`/`$0B`, RND seed `$0C`/`$0D`, cursor `$24`/`$25`/`$26`, key latch `$27`)
$0100 ─┼─ $01FF   hardware stack (S)
$0200 ─┼─ $02FF   monitor line buffer
$0300 ─┼─ $03FF   free RAM
$0400 ─┤
       │          glyph plane 80×24 (1920 bytes)
$0800 ─┤          (legacy GO samples sit inside glyphs)
$0B7F ─┤          last glyph
$0B80 ─┼─ $0BFF   free
$0C00 ─┼─ $D7FF   text-aware program load / free RAM
$2000 ─┼─ $3F3F   bitmap plane (Go `go65` video: 320×200, 1 bit/pixel; text mode is default)
$D800 ─┤
       │          color indices 80×24 (fg nibble / bg nibble)
$DF7F ─┤          last color index
$DF80 ─┼─ $DFFF   free
$E000 ─┤          16 × RGBA (64 bytes)
$E03F ─┤
$E040 ─┼─ $EFFF   free RAM
$F000 ─┼─ $F7FF   resident hex monitor (yield `$F7F0`)
$F800 ─┤          kernal text I/O (see [kernal.md](kernal.md): CHROUT `$FFD2`, RSCROLL `$FFD5`, SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, GETPAL `$FFE1`, RND `$FFE4`, RDKEY `$FD0C`, COUT `$FDED`, CLS `$FFE7`, SCROLL `$FFEA`, PLOT `$FFED`)
$FFEF ─┤
$FFFA ─┼─ $FFFF   IRQ/RESET/NMI vectors (not kernal code)
```

```mermaid
flowchart TB
  subgraph ram["64KiB Uint8Array"]
    direction TB
    zp["$0000–$00FF zero page"]
    st["$0100–$01FF stack"]
    glyphs["$0400–$0B7F glyphs"]
    load["$0C00–$D7FF programs"]
    colors["$D800–$DF7F fg/bg indices"]
    pal["$E000–$E03F RGBA palette"]
    mon["$F000–$F7FF monitor"]
    kern["$F800–$FFEF kernal"]
    zp --> st --> glyphs --> load --> colors --> pal --> mon --> kern
  end
```

## Planes

Index of row `r`, column `c` is `(r × 80) + c`. Glyph `$0400 + index`. Color byte `$D800 + index` is `(fg << 4) | bg`. Each of `fg` and `bg` is 0–15 and names palette slot `$E000 + (n × 4)` as `[R][G][B][A]`.

```
 glyph   [$0400] ... [$0B7F]
 index   [$D800] ... [$DF7F]    nibbles → palette slot
 palette [$E000 R G B A][$E004] ... [$E03C]   16 colors
```

```mermaid
flowchart LR
  cell["color byte"] --> fg["fg nibble"]
  cell --> bg["bg nibble"]
  fg --> pal["$E000 + n×4 RGBA"]
  bg --> pal
```

`writeString` and `fillCells` throw before writing if the run would pass row 23 column 79. `createComputer` fills `$E000`–`$E03F` with CGA-like defaults and must leave `$E040` unchanged. SETPAL writes one slot; GETPAL reads one.
