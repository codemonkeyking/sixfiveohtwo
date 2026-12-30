# Kernal text I/O

The ROM image has [`rom/kernal.asm`](../rom/kernal.asm) at `$F800`–`$FFF8`, with the block entries at `$E400`, the shape entries at `$E3F1`, the sprite entries at `$EDF1`, and the recorded sound entries at `$EA73`. Programs JSR the jump-table addresses below. The processor does not import the assembler or the host adapter; the 6502 image owns the screen writes.

The map is Apple- and C64-flavored, not a C64 KERNAL clone. Palette RAM at text bank `$1300`–`$16FF` is 256×RGBA in aux bank 1 (host default). SETPAL writes one slot; GETPAL reads one. In bitmap mode the alpha byte matters: the display blends the shown hires page over the other by it, and 255 is opaque ([ADR 0070](adr/0070-bitmap-alpha-blend.md)). Other kernal entries do not write the table. IRQ/RESET/NMI vectors `$FFFA`–`$FFFF` are not kernal code and stay untouched when the image loads.

Text-aware user programs load at `$0A00`. The text page and palette live in aux bank 1, and the kernal reaches them through the memory manager ([ADR 0067](adr/0067-aux-video-banks.md)), so it never changes RAMRD, RAMWRT, PAGE2, or `BANKSEL`. `$D000`–`$FFFF` is ROM; stores there are ignored ([ADR 0105](adr/0105-io-page-low-and-rom-from-d000.md)). Layout of the 80×24 page: [memory-map.md](memory-map.md).

## Jump table

| Name | JSR | Role |
| --- | --- | --- |
| WAIT | `$FCA8` | Delay A jiffies of 17050 cycles (1/60 s); keeps X, Y |
| RDKEY | `$FD0C` | Return one host key in A, or the next redirected input byte (`$04` at the end) |
| UMUL | `$FFB0` | Unsigned 16×16 → 32-bit product |
| SMUL | `$FFB3` | Signed 16×16 → 32-bit product |
| FOVAL | `$FF00` | Fill an oval on the `BANKSEL` hires bank |
| OVAL | `$E3F1` | Outline the same oval |
| RECT | `$E3F4` | Outline a rectangle given two corners |
| FRECT | `$E3F7` | Fill the same rectangle |
| POLY | `$E3FA` | Outline a polygon from a table of points |
| FPOLY | `$E3FD` | Fill the same polygon by the even-odd rule |
| UDIV | `$FFB6` | Unsigned 32÷16 |
| SDIV | `$FFB9` | Signed 32÷16 |
| USQRT | `$FFBC` | Integer square-root |
| TEXT | `$FFC0` | `$28` = 0 (text page) |
| GRAPH | `$FFC3` | `$28` = 1 (show the PAGE2 hires page, 8 bpp) |
| BCLS | `$FFC6` | Fill the 320×200 `BANKSEL` hires bank with 0 |
| HPLOT | `$FFC9` | `bank[Y×320+X]` = A in the `BANKSEL` bank; X in `$12`/`$13` |
| HLINE | `$FFCC` | Copy `$14`/`$15` bytes from `$16`/`$17` onto the `BANKSEL` bank at (`$12`/`$13`, Y) |
| WRAP | `$FFCF` | Word-wrap a NUL-terminated block |
| CHROUT | `$FFD2` | Write A at the cursor and advance, or to the redirected output file |
| RSCROLL | `$FFD5` | Move the page down one row |
| SETCOL | `$FFD8` | Store A in packed color `$26` |
| GETCOL | `$FFDB` | Load packed color `$26` into A |
| SETPAL | `$FFDE` | Copy four RGBA bytes into palette slot X |
| GETPAL | `$FFE1` | Copy four RGBA bytes from palette slot X |
| RND | `$FFE4` | Next 8-bit value in A from seed `$0C`/`$0D` |
| COUT | `$FDED` | Same as CHROUT |
| CLS | `$FFE7` | Blank the page and home the cursor |
| SCROLL | `$FFEA` | Move the page up one row |
| PLOT | `$FFED` | Set cursor from X, Y |
| BCOPY | `$FFF0` | Copy the `BANKSEL` hires bank (2 or 3) over the other hires bank; anything else does nothing |
| HCHAR | `$FFF3` | Draw the 8×8 glyph for A at (`$12`/`$13`, Y) on the `BANKSEL` hires bank, ink `$1B`, optional background `$1C` |
| LINE | `$FFF6` | Draw a line in color A from (`$12`/`$13`, Y) to (`$14`/`$15`, `$16`) on the `BANKSEL` hires bank |
| PRINT | `$E400` | Print the NUL-terminated string at `$0E`/`$0F` in blocks |
| PRINTN | `$E403` | Print `$14`/`$15` bytes at `$0E`/`$0F` in blocks |
| TRNDRAW | `$EDF1` | Draw turned picture A where SPRDRAW would draw its sprite |
| SPRTURN | `$EDF4` | Turn sprite A by Y/256 of a turn into picture X |
| SPRPUT | `$EDF7` | Copy 128 bytes from main `$16`/`$17` to sprite A |
| SPRPLOT | `$EDFA` | Pixel Y of sprite X takes color A |
| SPRDRAW | `$EDFD` | Draw sprite A at (`$12`/`$13`, Y); X is the palette row and flips |
| WAVPLAY | `$EA73` | Play the `.wav` or MP3 file named at `$0E`/`$0F` |
| WAVSTOP | `$EA76` | Stop it |
| MCOPY | `$E406` | Copy `$14`/`$15` bytes from main `$16`/`$17` to main `$18`/`$19` |
| MFILL | `$E409` | Store A in `$14`/`$15` bytes at main `$18`/`$19` |

`$FF00`, `$FFB0`, `$FFB3`, `$FFB6`, `$FFB9`, `$FFBC`, `$FFC0`, `$FFC3`, `$FFC6`, `$FFC9`, `$FFCC`, `$FFCF`, `$FFD2`, `$FFD5`, `$FFD8`, `$FFDB`, `$FFDE`, `$FFE1`, `$FFE4`, `$FDED`, `$FFE7`, `$FFEA`, `$FFED`, `$FFF0`, `$FFF3`, `$FFF6`, and `$E3F1`–`$E3FD` are three-byte `JMP` stubs. `$FD0C` is the RDKEY body and `$FCA8` is the WAIT body; the host waits for a key at `$FD11`, after its standard-input check (ADR 0068). HCHAR's body is at `$EF00` and LINE's at `$EE00`. The rest of the bodies sit from `$F800` upward.

IIe-style switches in the I/O page: RAMRD `$0802`/`$0803`, RAMWRT `$0804`/`$0805`, PAGE2 `$0854`/`$0855`, status `$0813`/`$0814`/`$081C`. `BANKSEL` (`$0870`) names the aux bank (bits 1–0) and 32KiB half (bit 2) that the CPU window `$2000`–`$9FFF` reaches while RAMRD or RAMWRT is on. PAGE2 off shows hires page 1 (bank 2), on shows hires page 2 (bank 3).

## Memory manager — `$0880`–`$088B`

A host-side copy engine, like the C64 RAM Expansion Unit, that moves bytes between main memory and the aux banks without the window ([ADR 0067](adr/0067-aux-video-banks.md)). The kernal's text and bitmap routines use it; programs may too.

| Register | Address | Meaning |
| --- | --- | --- |
| `MMMAIN` | `$0880`/`$0881` | main address (stash source, fetch target) |
| `MMOFF` | `$0882`/`$0883` | bank offset (source for move) |
| `MMBANK` | `$0884` | bank 1–3 |
| `MMLEN` | `$0885`/`$0886` | byte count (0 does nothing) |
| `MMCMD` | `$0887` | store runs: `MMSTASH` 0 main → bank, `MMFETCH` 1 bank → main, `MMFILLC` 2 fill, `MMMOVE` 3 move within the bank, `MMCOPY` 4 copy to bank `MMDBANK`, `MMMAINM` 5 main `MMMAIN` → main `MMDST`, `MMMAINF` 6 fill main at `MMMAIN`, `MMRECT` 7 copy a rectangle, `MMRECTK` 8 the same without the color `MMKEY`, `MMRECTP` 9 a rectangle of 4-bit pixels; reads `$00` done or `$FF` refused |
| `MMFILL` | `$0888` | fill byte |
| `MMDST` | `$0889`/`$088A` | move and copy destination offset |
| `MMDBANK` | `$088B` | copy destination bank 1–3 |
| `MMROWS` | `$0860` | rectangle rows (0 does nothing) |
| `MMSSTR` | `$0861`/`$0862` | added to the source offset after each row |
| `MMDSTR` | `$0863`/`$0864` | added to the destination offset after each row |
| `MMKEY` | `$0865` | the see-through color `MMRECTK` skips |
| `MMPAL` | `$0866` | for `MMRECTP`: bits 7–4 the palette row, bit 0 start each row at the low nibble, bit 1 read right to left |

A rectangle ([ADR 0116](adr/0116-block-copy-and-print.md)) is `MMROWS` rows of `MMLEN` bytes, from `MMOFF` in `MMBANK` to `MMDST` in `MMDBANK`. For these two commands `MMBANK` 0 is main memory. Use a stride of 320 on a hires page and the picture's width for a packed picture. Nothing is clipped: to draw at an edge, shorten the rows and move the offsets.

Commands run at once and add no cycles. Offsets wrap at 16 bits inside the bank. Move is overlap-safe. Fetch drops bytes aimed at the I/O page `$0800`–`$09FF` or ROM `$D000`–`$FFFF`. A bank outside 1–3 (the destination too, for copy) or an unknown command changes nothing. Copy between two different banks is how BCOPY moves a 64,000-byte page. The registers keep their values after a command. `include/kernal.asm` names them, plus `TXGLYPH` `$0400`, `TXCOLOR` `$0B80`, and `TXPAL` `$1300` for the text bank offsets.

## Zero page

| Address | Name | Meaning |
| --- | --- | --- |
| `$0A`/`$0B` | palette pointer | Source for SETPAL, destination for GETPAL |
| `$0C`/`$0D` | RND seed | 16-bit xorshift state; a zero seed becomes 1 |
| `$0E`/`$0F` | text pointer | Text for WRAP, PRINT and PRINTN; file name for WAVPLAY |
| `$10`/`$11` | WRAP margin / last column | Live WRAP state; SCROLL does not use these |
| `$12`/`$13` | HPLOT/HLINE X | 16-bit column 0–319 |
| `$14`/`$15` | HLINE length, block length, LINE X1 | Byte count to copy (also PRINTN, MCOPY, MFILL); end X of LINE, RECT and FRECT |
| `$16`/`$17` | HLINE, MCOPY and SPRPUT source, LINE Y1 and color, POLY table | Pointer on main to the pixel indexes; LINE, RECT and FRECT end Y in `$16`, scratch color in `$17`; POLY and FPOLY point table |
| `$18`/`$19` | FOVAL and OVAL rx, block destination, FPOLY work area | Horizontal radius (8-bit in `$18`); MCOPY and MFILL destination; pointer to 16 bytes a point |
| `$1A` | FOVAL and OVAL ry | Vertical radius |
| `$1B`/`$1C`/`$1D` | HCHAR ink, background, flags | Ink index, clear-pixel index, and bit 7 = paint clear pixels |
| `$24` | column | 0–79 |
| `$25` | row | 0–23 in range; CHROUT treats 24 as “scroll then write on row 23” |
| `$26` | packed color | `(fg << 4) \| bg`; each nibble 0–15 names a text bank `$1300` palette slot |
| `$27` | key latch | `$00` empty; otherwise bit 7 set and the key in bits 0–6 |
| `$28` | video mode / monitor yield | `$00` text, `$01` bitmap; the monitor also yields request codes here |
| `$00`/`$01` | UMUL/SMUL A | 16-bit factor; also general scratch |
| `$02`/`$03` | UMUL/SMUL B | 16-bit factor |
| `$04`–`$07` | product | 32-bit little-endian result |
| `$00`–`$09` | scratch | Clobbered by CHROUT, SCROLL, RSCROLL, CLS, SETPAL, GETPAL, WRAP, PRINT, PRINTN, BCLS, HPLOT, HLINE, UMUL, SMUL, UDIV, SDIV, USQRT, LINE, the shapes, the sprites, and WAVPLAY |

Do not keep live pointers in `$00`–`$09` across those calls. SETPAL and GETPAL leave `$0A`/`$0B` as the caller set them.

## Screen cells

All page offsets are in the text bank. Index of row `r`, column `c` is `(r × 80) + c`. Glyph at `$0400 + index`. Color byte at `$0B80 + index` is `$26` at write time. Routines that fill or scroll a row write `$20` into glyphs and `$26` into color RAM. They must not write `$1300`, the first palette byte.

## RDKEY — `$FD0C`

Returns one key in A with bit 7 clear, then stores `$00` at `$27`. Does not write glyph or color RAM.

| | |
| --- | --- |
| In | Latch `$27`, or a host key if `$27` is `$00` |
| Out | A = key `$00`–`$7F`; `$27` = `$00`; X = `$00` |
| Clobbers | A, X |

When `$27` is already nonzero, the routine strips bit 7 (`AND #$7F`) and returns that value. `$C1` in the latch becomes A=`$41`.

When `$27` is `$00`, `runHosted` / `jsrHosted` pause at `$FD0C` before executing the instruction. The host stores `key | $80` at `$27` and resumes without changing PC. If no key is ready, the pause returns to the event loop so the CPU does not spin. Bare `runFromMemory` without a pause hook just executes the load of `$00`.

The resident monitor reads the `*` line through RDKEY into `$0200`. User programs may JSR `$FD0C` the same way.

## UMUL — `$FFB0`

Unsigned 16×16 multiply. `$00`/`$01` × `$02`/`$03` → `$04`–`$07` (little-endian 32-bit). Sixteen passes; if `$02`/`$03` is zero the remaining shifts are skipped. The body is at `$FE00`; `$FFB0` is a JMP stub.

| | |
| --- | --- |
| In | `$00`/`$01` A; `$02`/`$03` B |
| Out | `$04`–`$07` product |
| Clobbers | A, Y, `$00`–`$09` |

## UDIV — `$FFB6`

Unsigned 32÷16. Dividend `$04`–`$07`, divisor `$00`/`$01`. Quotient `$04`/`$05`, remainder `$06`/`$07`. Zero divisor sets carry and leaves `$00`–`$07` unchanged.

## SDIV — `$FFB9`

Signed 32÷16 using abs, UDIV, and sign restore. Zero divisor sets carry and does not write the quotient.

## USQRT — `$FFBC`

`floor(sqrt(n))` of unsigned `$00`/`$01` back into `$00`/`$01`.

## Shapes

FOVAL, OVAL, RECT, FRECT, POLY and FPOLY ([ADR 0118](adr/0118-hires-shapes.md)) draw in color A on the `BANKSEL` hires bank, and draw nothing when that is not bank 2 or 3. All are cut off at the page edge, so a shape may start or end off screen, and an outline gets no edge along the side of the screen. X is signed and 16 bits; a row in Y or `$16` is 0–255. All of them clobber A, X, Y, `$00`–`$09`, `$12`–`$23` and `$2F`, and keep the rest of zero page.

### FOVAL — `$FF00`, OVAL — `$E3F1`

An axis-aligned oval; equal radii give a circle. FOVAL sets the pixels at (dx, dy) from the center with dx²·ry² + dy²·rx² ≤ rx²·ry². OVAL sets those of them that have a neighbor outside. A radius of 0 gives a line or one pixel. A disk of radius 40 takes 29,965 cycles. Until ADR 0118 FOVAL filled the box around the oval; use FRECT for that.

| | |
| --- | --- |
| In | A color; `$12`/`$13` center X; Y center row; `$18` rx and `$1A` ry, 0–255 (`$19` is ignored) |

### RECT — `$E3F4`, FRECT — `$E3F7`

The rectangle with two opposite corners, both included, in either order. FRECT is one fill and one rectangle copy, at most about 400 cycles for any size.

| | |
| --- | --- |
| In | A color; `$12`/`$13` X0; Y row Y0; `$14`/`$15` X1; `$16` Y1 |

### POLY — `$E3FA`, FPOLY — `$E3FD`

POLY joins the points of a table in order, and the last to the first, with the pixels LINE would draw. Each point is four bytes: X low, X high, Y low, Y high, both signed and from -4096 to 4095. One point draws one pixel and none draws nothing.

FPOLY also sets every pixel inside. The polygon may be concave or cross itself; the even-odd rule decides what is inside, so the middle of a star drawn as five crossing lines stays clear. It takes at most 16 points. With more it returns C=1 and draws nothing, and otherwise C=0.

| | |
| --- | --- |
| In | A color; Y number of points; `$16`/`$17` table; FPOLY: `$18`/`$19` a work area in main memory, 16 bytes for each point |
| Out | FPOLY: C=1 when refused |

The table and the work area are reached through the CPU, so keep them outside `$2000`–`$9FFF` while RAMRD or RAMWRT is on. A side that runs far off screen is still stepped pixel by pixel, up to 8,192 steps, so clip such points first when speed matters.

## Sprites

A sprite ([ADR 0119](adr/0119-packed-sprites.md)) is 16×16 pixels of 4 bits: 16 rows of 8 bytes, top row first, the left pixel of each pair in the high nibble. Bank 1 holds 32 of them, sprite n at offset `$2000 + n × 128`. They outlive the program that wrote them, so write yours before drawing.

All the sprite entries, the turning ones below included, clobber A, X, Y and `$00`–`$09` and keep the rest of zero page, the soft switches and `BANKSEL`. They return C=0 when done. For a sprite above 31, or a turned picture above 63, they return C=1 and do nothing.

### SPRPUT — `$EDF7`

| | |
| --- | --- |
| In | A sprite; `$16`/`$17` 128 bytes in main memory, whatever RAMRD is |

### SPRPLOT — `$EDFA`

| | |
| --- | --- |
| In | X sprite; Y pixel, row × 16 + column; A color 0–15 (the high bits are ignored) |

### SPRDRAW — `$EDFD`

Draws on the `BANKSEL` hires bank, and draws nothing when that is not bank 2 or 3. Color 0 is see-through. A color n becomes palette index row × 16 + n, so one sprite can appear in 16 color schemes. Row 0 is the sixteen default colors; the other rows start as grays, so set theirs with SETPAL.

The sprite is cut off at every edge of the page. Unlike in the shapes, rows 241 to 255 mean -15 to -1, so that a sprite can come in from the top; rows 200 to 240 draw nothing. A draw takes at most about 450 cycles.

| | |
| --- | --- |
| In | A sprite; `$12`/`$13` left column, signed; Y top row; X bits 7–4 palette row, bit 0 mirror left to right, bit 1 mirror top to bottom |

To move sprites, keep the background on hires page 2, and for each frame BCOPY it over page 1 and draw the sprites there, as `examples/sprites.asm` does. For an opaque picture, or one with more colors, use `MMRECT` or `MMRECTK` with whole bytes.

### SPRTURN — `$EDF4`

Renders a sprite, turned clockwise about its center, into a turned picture ([ADR 0120](adr/0120-turned-sprites.md)): 24×24 pixels of 4 bits, 24 rows of 12 bytes, the left pixel of each pair in the high nibble. Bank 1 holds 64 of them, picture p at offset `$3000 + p × 288`. The whole picture is written, with color 0 where the sprite does not reach, and the sprite is unchanged. The larger square keeps every corner at every angle.

A turn takes up to 84,000 cycles, about five frames. Turn each heading once, before the program needs it, and draw the pictures. Angles 0, 64, 128 and 192 copy the pixels exactly. Others take the nearest pixel, so thin lines come out ragged. Besides the usual scratch, SPRTURN uses the memory manager's registers `$0860`–`$0866` and `$0880`–`$088A`.

| | |
| --- | --- |
| In | A sprite; X picture, 0–63; Y angle, 256 to a full turn |

### TRNDRAW — `$EDF1`

Draws a turned picture as SPRDRAW draws a sprite: the same bank, palette row, flips, see-through color and clipping, in at most about 500 cycles. Give it the position the unturned sprite would have. The picture starts 4 pixels to the left of that and 4 above, so the center stays put while the angle changes. Rows 237 to 255 mean -19 to -1, and rows 204 to 236 draw nothing. The flips come after the turn, so a mirrored picture seems to turn the other way.

| | |
| --- | --- |
| In | A picture; `$12`/`$13` left column of the unturned sprite, signed; Y its top row; X bits 7–4 palette row, bit 0 mirror left to right, bit 1 mirror top to bottom |

`examples/spin.asm` renders 16 headings and flies a ship through them.

## SMUL — `$FFB3`

Signed 16×16 multiply. Takes absolute values of the same ZP factors, JSRs UMUL, then two’s-complements the 32-bit product when the input signs differed. The body follows UMUL; `$FFB3` is a JMP stub.

| | |
| --- | --- |
| In | `$00`/`$01` A; `$02`/`$03` B (two’s complement) |
| Out | `$04`–`$07` signed product |
| Clobbers | A, Y, `$00`–`$09` |

## HLINE — `$FFCC`

Copies a horizontal run of 8-bit palette indexes from main RAM onto the `BANKSEL` hires bank with one memory-manager stash. `$12`/`$13` is the start column, Y is the row, `$14`/`$15` is the byte count, `$16`/`$17` is the source pointer. Invalid start (X ≥ 320 or Y ≥ 200) or a zero count leaves the bank unchanged. The run is clipped at offset 64 000. Clobbers `$00`–`$09` and the length/pointer slots.

| | |
| --- | --- |
| In | `$12`/`$13` X; Y row; `$14`/`$15` count; `$16`/`$17` source |
| Out | bank pixels written |
| Clobbers | A, Y, `$00`–`$09`, `$14`–`$17` |

## HCHAR — `$FFF3`

Draws the 8×8 glyph for A on the `BANKSEL` hires bank ([ADR 0073](adr/0073-hires-font.md)). The font is 96 glyphs in text bank 1 at `$F800`–`$FAFF`, 8 row bytes each, bit 7 leftmost, so a program can redefine a glyph. A character outside `$20`–`$7E` draws as `$7F`, which is blank. `$12`/`$13` is the left column and Y the top row. Ink pixels get `$1B`. Clear pixels get `$1C` when bit 7 of `$1D` is set and are left alone otherwise. Each font row is drawn as a one-row rectangle cut off at the page edge, and X ≥ 320 or Y ≥ 200 draws nothing.

| | |
| --- | --- |
| In | A character; `$12`/`$13` X; Y row; `$1B` ink; `$1C` background; `$1D` bit 7 paints the background |
| Out | up to 64 pixels written; `$12`/`$13` kept |
| Clobbers | A, X, Y, `$00`–`$08`, `$1E`–`$22` |

## LINE — `$FFF6`

Draws a straight line on the `BANKSEL` hires bank ([ADR 0076](adr/0076-kernal-line.md)) with Bresenham's algorithm, one HPLOT per pixel, both ends included. A line with an end outside X 0–319 or Y 0–199 draws nothing. Its state lives in `$17`–`$1A` and `$1E`–`$23`.

| | |
| --- | --- |
| In | A color index; `$12`/`$13` X0; Y register Y0; `$14`/`$15` X1; `$16` Y1 |
| Out | pixels written; `$12`/`$13` left at X1 |
| Clobbers | A, X, Y, `$00`–`$08`, `$17`–`$1A`, `$1E`–`$23` |

## WRAP — `$FFCF`

Word-wraps a NUL-terminated string. `$0E`/`$0F` is the text pointer. X is the start column (left margin). Y is the start row. A is the last column that may hold a glyph; `$00` means 79. `$0A` starts a new line at the start column and is not written as a glyph. Spaces are wrap points; a wrap resumes at the start column. A word that is longer than the line splits at the last column. Packed color `$26` is used for each glyph (via CHROUT).

| | |
| --- | --- |
| In | `$0E`/`$0F` text; X column; Y row; A last column |
| Out | Glyphs written; cursor on the next row at the start column. If the next row would be 24, WRAP RTS with row 24 and does not scroll. |
| Clobbers | A, X, Y, `$00`–`$09`, `$0E`–`$11` |

```
LDA #<msg
STA $0E
LDA #>msg
STA $0F
LDX #0
LDY #0
LDA #0
JSR $FFCF
```

## PRINT — `$E400`, PRINTN — `$E403`

Print a string or a buffer from main memory ([ADR 0116](adr/0116-block-copy-and-print.md)). The page and cursor end up as if each byte had gone through COUT, but every run of plain characters is one glyph copy and one color fill, so a 74-character line takes about 1,600 cycles instead of 22,000. `$0A` starts a new line, as `$0D` does. PRINT stops at `$00`; PRINTN writes it as a glyph. While output is redirected the bytes go to the file.

The text is found through the CPU but copied from main memory, so keep it outside `$2000`–`$9FFF` while RAMRD is on.

| | |
| --- | --- |
| In | `$0E`/`$0F` text; for PRINTN, `$14`/`$15` byte count |
| Out | `$0E`/`$0F` at the NUL, or after the last byte with `$14`/`$15` zero |
| Clobbers | A, X, Y, `$00`–`$09` |

## MCOPY — `$E406`, MFILL — `$E409`

Copy or fill main memory with one memory-manager command. MCOPY is overlap-safe. Bytes aimed at the I/O page or ROM are dropped.

| | |
| --- | --- |
| In | `$14`/`$15` byte count; `$18`/`$19` destination; MCOPY: `$16`/`$17` source; MFILL: A value |
| Out | main memory written; the arguments, X and Y are kept |
| Clobbers | A |

## CHROUT — `$FFD2` (COUT `$FDED`)

Stores A as the glyph at (`$24`, `$25`), stores `$26` into the matching color cell, then advances the cursor one column. Column 80 wraps to column 0 and increments the row.

| | |
| --- | --- |
| In | A = glyph; `$24`/`$25` cursor; `$26` packed color |
| Out | Cursor advanced; cell written |
| Clobbers | A, Y, `$00`–`$05` (X is unused) |

If `$25` is 24 at entry, CHROUT JSRs SCROLL, sets `$25` to 23, then writes. That is how a full page takes another character from 6502 code.

`$FDED` is an Apple-style alias: `JMP` to the same body. The monitor prints dumps through COUT.

CHROUT does not interpret CR, LF, or backspace. Those are monitor line-editor concerns. A `$0D` in A is a glyph, not a newline.

```
LDA #$70
STA $26
LDX #0
LDY #0
JSR $FFED
LDA #$41
JSR $FFD2
```

That writes `A` in color `$70` at home and leaves the cursor at column 1.

## SCROLL — `$FFEA`

Copies glyph rows 1–23 onto 0–22 and the matching color bytes, then fills row 23 with `$20` and `$26`. Does not change `$24`/`$25`.

| | |
| --- | --- |
| In | `$26` color for the new bottom row |
| Out | Page shifted up one row |
| Clobbers | A, X, Y, `$00`–`$09` |

CHROUT calls this when the cursor row is 24. Programs may JSR `$FFEA` themselves (see `examples/scroll.asm`).

## RSCROLL — `$FFD5`

Copies glyph rows 0–22 onto 1–23 from the high end of each plane, then fills row 0 with `$20` and `$26`. Does not change `$24`/`$25`.

| | |
| --- | --- |
| In | `$26` color for the new top row |
| Out | Page shifted down one row |
| Clobbers | A, X, Y, `$00`–`$09` |

`examples/hello-world.asm` JSRs RSCROLL after the centered greeting so the line walks toward the bottom of the page.

## CLS — `$FFE7`

Fills text bank glyphs `$0400`–`$0B7F` with `$20` and color RAM `$0B80`–`$12FF` with `$26` (two memory-manager fills), then sets `$24` and `$25` to 0. Does not write `$1300`.

| | |
| --- | --- |
| In | `$26` fill color |
| Out | Blank page; cursor at 0, 0 |
| Clobbers | A, X, Y, `$00`–`$03`, `$08`–`$09` |

This is a RAM clear. It does not erase the host terminal. `CLEAR_TERMINAL` in `crates/display` is the ANSI erase used by the scroll examples.

## PLOT — `$FFED`

Stores X into `$24` and Y into `$25` when X is 0–79 and Y is 0–23. If X is 80 or more, or Y is 24 or more, the cursor is unchanged. Does not write glyph or color RAM.

| | |
| --- | --- |
| In | X = column, Y = row |
| Out | `$24`/`$25` updated when in range |
| Clobbers | none of A, X, Y |

```
LDX #33
LDY #11
JSR $FFED
```

`examples/hello-world.asm` uses that pair before CHROUT of `Hello, World!`.

## SETCOL — `$FFD8`

Stores A in `$26`. Does not write glyph RAM, color RAM, or palette RAM.

| | |
| --- | --- |
| In | A = packed color |
| Out | `$26` = A |
| Clobbers | none of A, X, Y |

```
LDA #$70
JSR $FFD8
```

## GETCOL — `$FFDB`

Loads `$26` into A. Does not write `$26`, glyph RAM, color RAM, or palette RAM.

| | |
| --- | --- |
| In | `$26` packed color |
| Out | A = `$26` |
| Clobbers | A |

## SETPAL — `$FFDE`

Stashes four bytes from (`$0A`, `$0B`) into text bank `$1300 + (X × 4)` for X = 0–255. Does not write text bank `$1700`.

| | |
| --- | --- |
| In | X = slot 0–255; `$0A`/`$0B` source pointer |
| Out | One RGBA slot replaced |
| Clobbers | A, Y, `$08`–`$09` |

```
LDA #<rgba
STA $0A
LDA #>rgba
STA $0B
LDX #1
JSR $FFDE
```

## GETPAL — `$FFE1`

Fetches four bytes from text bank `$1300 + (X × 4)` to (`$0A`, `$0B`) for X = 0–255.

| | |
| --- | --- |
| In | X = slot 0–255; `$0A`/`$0B` destination pointer |
| Out | Four RGBA bytes at the pointer |
| Clobbers | A, Y, `$08`–`$09` |

## RND — `$FFE4`

Updates the 16-bit seed at `$0C`/`$0D` (xorshift with 7, 9 and 8) and returns the low byte in A. A zero seed is bumped to 1 before the shift so the generator cannot stick at zero. Does not write glyph, color, or palette RAM.

| | |
| --- | --- |
| In | Seed `$0C`/`$0D` |
| Out | A = next byte; seed advanced |
| Clobbers | A |

## WAIT — `$FCA8`

Returns after A jiffies, one jiffy being 17050 cycles (1/60 s at 1,023,000 Hz), plus at most 64 cycles. A = 0 returns at once. It is a counted busy loop in the kernal ([ADR 0072](adr/0072-kernal-wait.md)); it does not show the page or read keys.

| | |
| --- | --- |
| In | A = jiffies |
| Out | A = `$00` |
| Clobbers | nothing else (X, Y, and zero page are kept) |

## Timer interrupts — `$0890`

The interval timer is in the I/O page, not the kernal ([ADR 0113](adr/0113-interval-timer-and-irq.md)); `include/kernal.asm` names its registers. To sleep, set `TMRPER`, store `TMRRUN` to `TMRCTL`, then store to `TMRHALT` and `TMRSTAT` once per tick. Without the store to `TMRSTAT`, which acknowledges the tick, the next `TMRHALT` returns at once. For interrupts, put the handler's address in `TMRVEC`, turn on `TMRIRQ` and run `CLI`.

A handler saves A, X and Y if it changes them, stores to `TMRSTAT` to acknowledge, and ends in `RTI`. It must not call the kernal, use `$00`–`$09`, or use the memory manager: it may have interrupted any of them.

## RAM under the ROM — `$0808`

The kernal shares its addresses with 12 KB of RAM ([ADR 0158](adr/0158-ram-under-the-rom.md)). `STA LCWRO` once lets stores to `$D000`–`$FFFF` write it, and the kernal can still be called. Loads read it between `STA LCRDO` and `STA LCRDF`; there, call nothing in the ROM, and set I if a timer IRQ is on. MCOPY is in the ROM, so to copy from the RAM set the memory manager's registers, turn loads on, store `MMMAINM` to `MMCMD`, and turn them off.

## Joystick and mouse — `$08E0`

The port is in the I/O page ([ADR 0157](adr/0157-joystick-and-mouse.md)) and needs a window; without one it reads `$00`. The arrow keys are the directions and the space bar is fire. On macOS a gamepad works them too ([ADR 0188](adr/0188-mouse-in-vi-and-gamepads.md)): its left stick or its cross, and any of the four buttons on the right.

| Register | Holds |
| --- | --- |
| `JOYSTK` `$08E0` | What is held: `JOYUP`, `JOYDOWN`, `JOYLEFT`, `JOYRIGHT`, `JOYFIRE` |
| `JOYHIT` `$08E1` | The same bits, pressed since the last store here |
| `JOYCTL` `$08E2` | `JOYONLY`: the keys of the joystick are not typed, until the program ends |
| `MOUBTN` `$08E4` | What is held: `MOULEFT`, `MOURIGHT`, `MOUMID`; `MOUON` while the pointer is on the picture |
| `MOUHIT` `$08E5` | The buttons pressed since the last store here |
| `MOUX`, `MOUY` `$08E6`, `$08E8` | Hires column, 0 to 319 (low byte first), and row, 0 to 199 |
| `MOUCOL`, `MOUROW` `$08E9`, `$08EA` | Text column and row |
| `MOUWHL` `$08EB` | Rows that the wheel turned since the last store here: 1 to 127 down, `$FF` to `$80` up |
| `MOUCTL` `$08EC` | `MOUTYPED`: a click and a turn type a key, until the program ends |

Once a frame, take `JOYSTK` ORed with `JOYHIT` and store to `JOYHIT`: that misses no tap. Load `MOUX` before the other places, as that load captures all of them. Off the picture they keep the last place. `examples/paint.asm` draws with the mouse, and `swarm` flies with the joystick.

A program that waits in `KRDKEY`, as `vi` does, stores `MOUTYPED` to `MOUCTL`. Then a click or a turn of the wheel gives it the key `MOUKEY` (`$1D`), and it looks at `MOUHIT` and `MOUWHL`. There is only one such key until it stores to one of these two, so it has to do that also when it does not want the mouse.

## Serial line — `$08F0`

The serial port is in the I/O page ([ADR 0160](adr/0160-serial-port.md)) and has a line when `six` runs with `-serial`. To send, wait for `SERTX` in `SERSTAT` and store to `SERDATA`. To receive, load `SERDATA` when `SERSTAT` has `SERRX`. `SERDCD` tells that the other side is not there; bytes that came before it hung up can still be taken. `SERDSR` tells that there is no line at all. `examples/bin/term.asm` does all of it.

## Model railroad — `$08D0`

The DCC port is in the I/O page ([ADR 0201](adr/0201-a-port-to-a-model-railroad.md)) and has a line when `six` runs with `-dcc`. Begin with `DCCNEW` in `DCCCMD`. While `DCCSTAT` has `DCCEVENT`, read `DCCKIND`, `DCCNUM` and `DCCVAL`, then store to `DCCSTAT` for the next event. To move a turnout, store its number, `DCCON` and perhaps `DCCCLOSE` in `DCCVAL`, and `DCCTURN` in `DCCCMD`; about a tenth of a second later do the same without `DCCON`, so that its output goes off. `DCCCMD` reads `$FF` when the port refused. With `DCCTELLS` in `DCCSTAT` the event `DCCPOWER` tells of the track power; without it, `DCCCOUNT` moves while the track has power. Before a program ends it waits for `DCCROOM`, which says that all is sent. `examples/bin/tower.c` does all of it.

## Sound — `$0900`

The sound device is in the I/O page ([ADR 0121](adr/0121-c64-like-sound.md)). For a square wave, store its period in cycles to `SNDPER` (1,023,000 / Hz at the default clock; 2325 is A4) and `SNDON` to `SNDCTL`. Store `SNDPUL` to let the note fade, or 0 to stop it at once. Time notes with `WAIT` or the timer. `examples/beep.asm` plays three. Every store acts at once.

| Register | Voices 1, 2, 3 | Holds |
| --- | --- | --- |
| `SNDCTL` | `$0900`, `$0910`, `$0920` | `SNDGATE` holds the note. `SNDTRI`, `SNDSAW`, `SNDPUL` and `SNDNOI` choose the waveform. `SNDSYNC` restarts the wave with its source's, `SNDRING` inverts the triangle in the second half of its source's wave, `SNDTEST` holds the wave at its start |
| `SNDDUTY` | `$0901`, `$0911`, `$0921` | Pulse width in 1/256 of a wave |
| `SNDPER` | `$0902`, `$0912`, `$0922` | Period in cycles, low byte first; below 2 is silent |
| `SNDAD` | `$0904`, `$0914`, `$0924` | Attack in the high four bits, decay in the low |
| `SNDSR` | `$0905`, `$0915`, `$0925` | Sustain level in the high four bits, release in the low |

The names of voices 2 and 3 end in the voice, as in `SNDCTL2` and `SNDPER2H`. The source of voices 1, 2 and 3 is voice 3, 1 and 2, and it need not sound itself.

| Shared register | Holds |
| --- | --- |
| `SNDVOL` `$0930` | Volume, 0 to 15 |
| `SNDFLT` `$0931` | Bits 0–2 send voices 1–3 through the filter, and `SNDSMP` the samples; `SNDLOW`, `SNDBAND` and `SNDHIGH` choose its outputs; `SNDMUTE3` silences voice 3 beside the filter |
| `SNDCUT` `$0932` | Cutoff, as the period of its frequency; 0 is fully open (16 kHz) |
| `SNDRES` `$0934` | Resonance, 0 to 15 |
| `SNDROOM` `$0935` | Reverb: how long the room rings in the high four bits, how loud in the low; a low half of 0 turns it off |

A note rises to full in the attack time, falls to the sustain level in the decay time and stays there until the gate closes. Attacks of 0 to 15 take 2, 8, 16, 24, 38, 56, 68, 80, 100, 250, 500, 800, 1000, 3000, 5000 and 8000 ms; decay and release take three times as long from full to silence. Rooms 0 to 15 ring for 0.3, 0.4, 0.5, 0.6, 0.75, 0.9, 1.1, 1.4, 1.7, 2.1, 2.7, 3.3, 4.2, 5.2, 6.4 and 8 seconds, and add to the level: turn `SNDVOL` down to about 10 when three voices play in a large one. The room falls silent when the program ends, so wait for it.

To play a note again, close the gate and open it: the attack starts from the level the note had.

## Host versus 6502

| Job | Where |
| --- | --- |
| Screen write from a program | JSR CHROUT / SCROLL / RSCROLL / CLS / PLOT |
| Packed color or palette slot | JSR SETCOL / GETCOL / SETPAL / GETPAL |
| Random byte | JSR RND |
| 16×16 multiply, divide, sqrt | JSR UMUL / SMUL / UDIV / SDIV / USQRT |
| Circle, oval, square, rectangle or polygon, filled or outlined | JSR FOVAL / OVAL / FRECT / RECT / FPOLY / POLY |
| Sprite, turned or not | JSR SPRPUT / SPRPLOT / SPRDRAW / SPRTURN / TRNDRAW |
| Key from stdin | JSR RDKEY; host fills `$27` |
| Build the ROM image | `make tools`, which has `asm` build it ([ADR 0161](adr/0161-prebuilt-rom-image.md)) |
| Format the page for a terminal | `crates/display` `format_text_page` |
| Host fill or copy without JSR | `crates/text` (`write_string`, `write_cell`) |

`examples/lorem.asm` fills the page through CHROUT, then JSRs RDKEY so the window stays until a key. `examples/scroll.asm` and `examples/rscroll.asm` BRK between frames so the host runner can reprint, then wait the same way. `examples/hello-world.asm` SCROLLs the Lorem off, PLOTs, CHROUTs the greeting, RSCROLLs, then JSRs RDKEY. `examples/wheel.asm` fills packed `$00` then SETPALs slot 0 through a violet-to-red visible-spectrum table (about 380 to 700 nm) until `$27` is set. `examples/life.asm` seeds a Gosper glider gun of `O` on a 50×23 board (row 0 is an exit banner) beside a `|` and 26-column rules panel, steps B3/S23 with foreground health, and BRKs until `$27` is set. `examples/ttt.asm` is human-versus-computer tic-tac-toe (computer O first). `examples/dots.asm` GRAPH/BCLS/HPLOTs three 8 bpp pixels on hires page 1 then RDKEY. `examples/shapes.asm` draws each shape filled and outlined, then RDKEY. `examples/sprites.asm` moves four sprites over a background from page 2 until `$27` is set. `examples/mandel.asm` iterates `z → z² + c` on 320×200 hires page 1 (Q4.12, conjugate rows, bulb skip, dim SETPAL, HLINE) until `$27` is set. `examples/orbits.asm` draws the Sun and Earth through Neptune as disks each frame until `$27` is set, at `17·√AU` px from a Sun at (200, 100) so Neptune's whole orbit fits. Voyager 2 launches on 1977-08-20 and flies by fixed-point Sun gravity with patched-conic turns at Jupiter, Saturn, Uranus and Neptune (constants fitted by `fit_the_constants` in `crates/computer/tests/orbits.rs`), leaving a green trail; one Earth orbit is about 1 minute of the 1.023 MHz host clock.

## Not in this image

There is no kernal GETIN distinct from RDKEY, no CHRIN line editor, and no file I/O (save and load are monitor host requests). Decimal CHROUT of numbers is a program concern.

## Recorded sound — `$EA73` and `$0940`

WAVPLAY ([ADR 0122](adr/0122-play-wav-files.md), [ADR 0126](adr/0126-play-mp3-files.md)) plays a `.wav` or MP3 file from the mounted root. Point `TXTPTR` at its NUL-terminated name and call it once. The sound device then plays the file to its end by itself: it takes no cycles from the program, no interrupt, no timer and no file handle, so an animation runs as it would without it.

```asm
  LDA #<name
  STA TXTPTR
  LDA #>name
  STA TXTPTRH
  JSR KWAVPLAY
  BCS failed
```

| | |
| --- | --- |
| In | `$0E`/`$0F` = the name |
| Out | C=0, playing. C=1 with an error code in A when it cannot: `ENOENT`, `EISDIR`, `EMFILE`, `ENOSYS` with no root, or `EINVAL` for a file it cannot play. What played before then plays on |
| Clobbers | A, X, Y, `$00`–`$09`, `IOBUF` (`$0400`–`$04FF`) and the file device's registers |

From a `.wav` file it plays PCM of 8 or 16 bits, mono or stereo (heard as the average of both sides), at 4,000 to 44,100 Hz and of any length, and skips chunks it does not know. Any other file has to be an MP3, whatever its name: MPEG-1 or MPEG-2 Layer III at 16,000, 22,050, 24,000, 32,000, 44,100 or 48,000 Hz, mono or stereo, at constant or variable bit rate, with or without ID3 tags. A new file replaces the one that plays. WAVSTOP ends it early and clobbers A. Do not call either from an interrupt handler.

`SMPBUSY`, bit 7 of `SMPCTL`, reads 1 until the sound is over, so `LDA SMPCTL` and `BMI` wait for it. The sound stops when the program ends, and pauses while it waits in RDKEY. `SMPVOL` sets its level: 15, the power-on value, plays a file as loud as it was recorded, and 4 is about as loud as a voice, which suits a sound beside music.

A program can also play sound from memory, up to 8,192 bytes at a time:

| Name | Address | Meaning |
| --- | --- | --- |
| `SMPCTL` | `$0940` | `SMPRUN` plays, `SMP16` takes signed 16-bit samples (low byte first) and not unsigned bytes, `SMPSTER` takes a left and a right value for each |
| `SMPVOL` | `$0941` | Level, 0 to 15 |
| `SMPPER` | `$0942` | Period of a sample in 1/256 cycles: 261,888,000 / rate at the default clock. 0 holds the sound |
| `SMPPTR`, `SMPLEN` | `$0944`, `$0946` | A block in main memory and its bytes |
| `SMPCMD` | `$0948` | `SMPPUT` copies the block to the queue at once, `SMPCLR` drops everything, `SMPFILE` plays an open file of samples, and `SMPMP3` an open MP3 file from its start, for which it sets `SMPCTL` and `SMPPER`. Reads 0, or `$FF` when refused: no room, a file is playing, a bad handle, or not an MP3 file, which is then closed |
| `SMPLEFT` | `$0949` | Bytes of the blocks still queued; read the low byte first |
| `SMPHND`, `SMPSIZE` | `$094B`, `$094C` | For `SMPFILE`: the handle, and how many bytes to play from its position (4 bytes). `SMPMP3` needs the handle only |
