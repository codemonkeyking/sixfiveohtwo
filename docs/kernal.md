# Kernal text I/O

`createComputer` assembles [`rom/kernal.asm`](../rom/kernal.asm) into `$F800`–`$FFEF`. Programs JSR the jump-table addresses below. The processor does not import the assembler or the host adapter; the 6502 image owns the screen writes.

The map is Apple- and C64-flavored, not a C64 KERNAL clone. Palette RAM `$E000`–`$E03F` is video firmware (host default). SETPAL writes one slot; GETPAL reads one. Other kernal entries do not write the table. IRQ/RESET/NMI vectors `$FFFA`–`$FFFF` are not kernal code and stay untouched when the image loads.

Text-aware user programs load at `$0C00`. Layout of the 80×24 page: [memory-map.md](memory-map.md).

## Jump table

| Name | JSR | Role |
| --- | --- | --- |
| RDKEY | `$FD0C` | Return one host key in A |
| WRAP | `$FFCF` | Word-wrap a NUL-terminated block |
| CHROUT | `$FFD2` | Write A at the cursor and advance |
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

`$FFCF`, `$FFD2`, `$FFD5`, `$FFD8`, `$FFDB`, `$FFDE`, `$FFE1`, `$FFE4`, `$FDED`, `$FFE7`, `$FFEA`, and `$FFED` are three-byte `JMP` stubs. `$FD0C` is the RDKEY body. The rest of the bodies sit from `$F800` upward.

## Zero page

| Address | Name | Meaning |
| --- | --- | --- |
| `$0A`/`$0B` | palette pointer | Source for SETPAL, destination for GETPAL |
| `$0C`/`$0D` | RND seed | 16-bit xorshift state; a zero seed becomes 1 |
| `$0E`/`$0F` | WRAP pointer | NUL-terminated text for WRAP |
| `$10`/`$11` | WRAP margin / last column | Live WRAP state; SCROLL does not use these |
| `$24` | column | 0–79 |
| `$25` | row | 0–23 in range; CHROUT treats 24 as “scroll then write on row 23” |
| `$26` | packed color | `(fg << 4) \| bg`; each nibble 0–15 names an `$E000` palette slot |
| `$27` | key latch | `$00` empty; otherwise bit 7 set and the key in bits 0–6 |
| `$00`–`$09` | scratch | Clobbered by CHROUT, SCROLL, RSCROLL, CLS, SETPAL, GETPAL, RND, and WRAP |

Do not keep live pointers in `$00`–`$09` across those calls. SETPAL and GETPAL leave `$0A`/`$0B` as the caller set them.

## Screen cells

Index of row `r`, column `c` is `(r × 80) + c`. Glyph at `$0400 + index`. Color byte at `$D800 + index` is `$26` at write time. Routines that fill or scroll a row write `$20` into glyphs and `$26` into color RAM. They must not write `$0B80` or `$DF80`.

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

`examples/hello.asm` JSRs RSCROLL after the centered greeting so the line walks toward the bottom of the page.

## CLS — `$FFE7`

Fills glyphs `$0400`–`$0B7F` with `$20` and color RAM `$D800`–`$DF7F` with `$26`, then sets `$24` and `$25` to 0. Does not write `$0B80`.

| | |
| --- | --- |
| In | `$26` fill color |
| Out | Blank page; cursor at 0, 0 |
| Clobbers | A, X, Y, `$00`–`$03`, `$08`–`$09` |

This is a RAM clear. It does not erase the host terminal. `ClearTerminal` in `internal/display` is the ANSI erase used by the scroll examples.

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

`examples/hello.asm` uses that pair before CHROUT of `Hello, World!`.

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

Copies four bytes from (`$0A`, `$0B`) into `$E000 + (X × 4)` when X is 0–15. Does not write `$E040`. When X is 16 or more, palette RAM is unchanged.

| | |
| --- | --- |
| In | X = slot 0–15; `$0A`/`$0B` source pointer |
| Out | One RGBA slot replaced when in range |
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

Copies four bytes from `$E000 + (X × 4)` to (`$0A`, `$0B`) when X is 0–15. When X is 16 or more, the destination is unchanged.

| | |
| --- | --- |
| In | X = slot 0–15; `$0A`/`$0B` destination pointer |
| Out | Four RGBA bytes at the pointer when in range |
| Clobbers | A, Y, `$08`–`$09` |

## RND — `$FFE4`

Updates the 16-bit seed at `$0C`/`$0D` (xorshift) and returns the low byte in A. A zero seed is bumped to 1 before the shift so the generator cannot stick at zero. Does not write glyph, color, or palette RAM.

| | |
| --- | --- |
| In | Seed `$0C`/`$0D` |
| Out | A = next byte; seed advanced |
| Clobbers | A, Y, `$08`–`$09` |

## Host versus 6502

| Job | Where |
| --- | --- |
| Screen write from a program | JSR CHROUT / SCROLL / RSCROLL / CLS / PLOT |
| Packed color or palette slot | JSR SETCOL / GETCOL / SETPAL / GETPAL |
| Random byte | JSR RND |
| Key from stdin | JSR RDKEY; host fills `$27` |
| Assemble the image | `internal/assemble` via `computer.New` |
| Format the page for a terminal | `internal/display` `FormatTextPage` |
| Host fill or copy without JSR | `internal/text` (`WriteString`, `WriteCell`) |

`examples/lorem.asm` fills the page through CHROUT, then JSRs RDKEY so the window stays until a key. `examples/scroll.asm` and `examples/rscroll.asm` BRK between frames so the host runner can reprint, then wait the same way. `examples/hello.asm` SCROLLs the Lorem off, PLOTs, CHROUTs the greeting, RSCROLLs, then JSRs RDKEY. `examples/wheel.asm` fills packed `$00` then SETPALs slot 0 around a hue wheel until `$27` is set. `examples/life.asm` seeds a Gosper glider gun of `O` on a 50×23 board (row 0 is an exit banner) beside a `|` and 26-column rules panel, steps B3/S23 with foreground health, and BRKs until `$27` is set. `examples/ttt.asm` is human-versus-computer tic-tac-toe (computer O first).

## Not in this image

There is no kernal GETIN distinct from RDKEY, no CHRIN line editor, and no file I/O (save and load are monitor host requests). Decimal CHROUT of numbers is a program concern.
