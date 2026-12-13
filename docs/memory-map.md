# Memory map

The processor owns one 64KiB main array plus a second 64KiB aux bank. Addresses are 16-bit and wrap. Glyphs live at `$0400`–`$0B7F` (80×24). Per-cell color indices live at `$D800`–`$DF7F`. 256 RGBA palette entries live at `$E000`–`$E3FF` on main. Host helpers must not write `$0B80`, `$DF80`, or `$E400`. GRAPH mode rasters aux `y×320+x` as 8 bpp (64 000 bytes). RAMWRT maps CPU `$2000`–`$9FFF` onto 32KiB of that plane; PAGE2 selects the high half. Text mode remains the 80×24 glyph and color planes.

```
$0000 ─┬─ $00FF   zero page (palette pointer `$0A`/`$0B`, RND seed `$0C`/`$0D`, cursor `$24`/`$25`/`$26`, key latch `$27`)
$0100 ─┼─ $01FF   hardware stack (S)
$0200 ─┼─ $02FF   monitor line buffer
$0300 ─┼─ $03FF   free RAM (editor line register while E runs)
$0400 ─┤
       │          glyph plane 80×24 (1920 bytes)
$0800 ─┤          (legacy GO samples sit inside glyphs)
$0B7F ─┤          last glyph
$0B80 ─┼─ $0BFF   free (editor path while E runs)
$0C00 ─┼─ $D7FF   text-aware program load / free RAM (main)
$2000 ─┼─ $9FFF   RAMWRT/RAMRD window into aux 8 bpp (32KiB; PAGE2 = high half)
$C002 ─┼─ $C005   IIe RAMRD / RAMWRT
$C054 ─┼─ $C055   IIe PAGE2
$D800 ─┤
       │          color indices 80×24 (fg nibble / bg nibble)
$DF7F ─┤          last color index
$DF80 ─┼─ $DFFF   free
$E000 ─┤          256 × RGBA (1024 bytes)
$E3FF ─┤
$E400 ─┼─ $EFFF   resident editor (ADR 0059; gap buffer in aux page 1 via RAMRD/RAMWRT)
$F000 ─┼─ $F7FF   resident hex monitor (yield `$F7F0`)
$F800 ─┤          kernal text I/O (see [kernal.md](kernal.md): FOVAL `$FF00`, UMUL `$FFB0`, SMUL `$FFB3`, UDIV `$FFB6`, SDIV `$FFB9`, USQRT `$FFBC`, HPLOT `$FFC9`, HLINE `$FFCC`, CHROUT `$FFD2`, RSCROLL `$FFD5`, SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, GETPAL `$FFE1`, RND `$FFE4`, RDKEY `$FD0C`, COUT `$FDED`, CLS `$FFE7`, SCROLL `$FFEA`, PLOT `$FFED`)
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
