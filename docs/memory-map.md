# Memory map

The processor owns one 64KiB main array plus a second 64KiB aux bank. Addresses are 16-bit and wrap. Glyphs live at `$0400`–`$0B7F` (80×24). Per-cell color indices live at `$0B80`–`$12FF`. 256 RGBA palette entries live at `$1300`–`$16FF` on main. Programs load at `$A000`. The I/O page `$D000`–`$D0FF` holds the soft switches, and `$D100`–`$FFFF` is ROM: processor stores there are ignored, and `L`, `A`, `RUN`, and `go65` refuse files that write `$D000`–`$FFFF` ([ADR 0064](adr/0064-rom-above-d000.md)). `go65 -root dir` boots the OS shell in ROM at `$DA00`, with OS RAM at `$1800`–`$1FFF` ([ADR 0065](adr/0065-lightweight-os.md)). GRAPH mode rasters aux `y×320+x` as 8 bpp (64 000 bytes). RAMWRT maps CPU `$2000`–`$9FFF` onto 32KiB of that plane; PAGE2 selects the high half. Text mode remains the 80×24 glyph and color planes.

```
$0000 ─┬─ $00FF   zero page (palette pointer `$0A`/`$0B`, RND seed `$0C`/`$0D`, cursor `$24`/`$25`/`$26`, key latch `$27`, VIDMOD `$28`, monitor and OS request `$93`, OS syscall arguments `$A0`–`$AF`, shell scratch `$40`–`$4C` and `$B0`–`$BF`)
$0100 ─┼─ $01FF   hardware stack (S)
$0200 ─┼─ $02FF   monitor line buffer
$0300 ─┼─ $03FF   free RAM (vi yank buffer while vi runs)
$0400 ─┼─ $0B7F   glyph plane 80×24 (1920 bytes)
$0B80 ─┼─ $12FF   color indices 80×24 (fg nibble / bg nibble; status row 23 at `$12B0`)
$1300 ─┼─ $16FF   256 × RGBA palette (1024 bytes)
$1700 ─┼─ $17FF   free (vi path while vi runs)
$1800 ─┼─ $18FF   OS I/O buffer (IOBUF, 256-byte read/write blocks)
$1900 ─┼─ $19FF   OS current directory text (CWDBUF)
$1A00 ─┼─ $1AFF   OS copy of the command line (ARGPTR points here)
$1B00 ─┼─ $1FFF   reserved for the OS
$2000 ─┼─ $9FFF   main data RAM; RAMWRT/RAMRD window into aux 8 bpp (32KiB; PAGE2 = high half). No code here.
$A000 ─┼─ $CFFF   programs (default origin `$A000`, 12KiB; /bin programs and vi load here)
$D000 ─┼─ $D0FF   I/O page: RAMRD `$D002`/`$D003`, RAMWRT `$D004`/`$D005`, status `$D013`/`$D014`/`$D01C`, PAGE2 `$D054`/`$D055`
$D100 ─┼─ $D9FF   ROM: monitor extension (opcode tables, D listing, one-line assembler, CLS, cursor wait; ADR 0063), then free ROM
$DA00 ─┼─ $EFFF   ROM: OS shell (syscall jump table `$DA00`–`$DA1D`, cold entry `$DA1E`; ADR 0065), then free ROM
$F000 ─┼─ $F7FF   ROM: resident hex monitor (yield `$F7F0`)
$F800 ─┤          ROM: kernal text I/O (see [kernal.md](kernal.md): FOVAL `$FF00`, UMUL `$FFB0`, SMUL `$FFB3`, UDIV `$FFB6`, SDIV `$FFB9`, USQRT `$FFBC`, HPLOT `$FFC9`, HLINE `$FFCC`, CHROUT `$FFD2`, RSCROLL `$FFD5`, SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, GETPAL `$FFE1`, RND `$FFE4`, RDKEY `$FD0C`, COUT `$FDED`, CLS `$FFE7`, SCROLL `$FFEA`, PLOT `$FFED`)
$FFEF ─┤
$FFFA ─┼─ $FFFF   IRQ/RESET/NMI vectors (not kernal code)
```

```mermaid
flowchart TB
  subgraph ram["64KiB main memory"]
    direction TB
    zp["$0000–$00FF zero page"]
    st["$0100–$01FF stack"]
    glyphs["$0400–$0B7F glyphs"]
    colors["$0B80–$12FF fg/bg indices"]
    pal["$1300–$16FF RGBA palette"]
    data["$2000–$9FFF data / aux window"]
    load["$A000–$CFFF programs"]
    io["$D000–$D0FF I/O page"]
    rom["$D100–$FFFF ROM: extension, shell, monitor, kernal"]
    zp --> st --> glyphs --> colors --> pal --> data --> load --> io --> rom
  end
```

## Planes

Index of row `r`, column `c` is `(r × 80) + c`. Glyph `$0400 + index`. Color byte `$0B80 + index` is `(fg << 4) | bg`. Each of `fg` and `bg` is 0–15 and names palette slot `$1300 + (n × 4)` as `[R][G][B][A]`.

```
 glyph   [$0400] ... [$0B7F]
 index   [$0B80] ... [$12FF]    nibbles → palette slot
 palette [$1300 R G B A][$1304] ... [$133C]   16 colors
```

```mermaid
flowchart LR
  cell["color byte"] --> fg["fg nibble"]
  cell --> bg["bg nibble"]
  fg --> pal["$1300 + n×4 RGBA"]
  bg --> pal
```

`writeString` and `fillCells` throw before writing if the run would pass row 23 column 79. `createComputer` fills `$1300`–`$133F` with CGA-like defaults and must leave `$1340` unchanged. SETPAL writes one slot; GETPAL reads one.
