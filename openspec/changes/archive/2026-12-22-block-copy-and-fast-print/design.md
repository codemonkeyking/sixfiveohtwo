# Design

## Context

See proposal.md for motivation. What shapes the approach:

- The memory manager uses `$0880`–`$088B`; only four bytes of its slot are free. Slot `$0860` is free, and `$08E0`/`$08F0` are reserved for the joystick and serial ports.
- The kernal jump table is full up to the vectors at `$FFFA`. The kernal's own window has no hole over 169 bytes; the largest free block is `$DF8E`–`$E7FF` (2,162 bytes). Total free ROM is 4,071 bytes.
- The memory manager adds no cycles, so only the 6502's setup and scanning cost anything.

Measured on the current code:

| Work | Cycles |
|---|---|
| CHROUT, one character, with its LDA, JSR and RTS | 265 |
| 74-character line, COUT loop | 21,994 |
| Same line, CHROUT loop | 20,366 |
| Same line, WRAP | 29,151 |
| HCHAR, clear pixels skipped | 9,526 |
| HCHAR, clear pixels painted | 18,634 |

## Goals / Non-Goals

**Goals:** programs that already call CHROUT, WRAP or HCHAR get faster without a change; the rectangle copy is general enough for sprites.

**Non-Goals:** block output through the standard-I/O port, a rectangle fill, scaling or rotation, new color modes.

## Decisions

### Kernal entries, not syscalls

The `$D900` table is for the OS and its files. Copying and printing need neither, and `go65 file.asm` runs without a root, so the entries belong to the kernal. A second kernal jump table starts at `$E400`, with the bodies after it:

| Entry | Address | In |
|---|---|---|
| PRINT | `$E400` | `$0E`/`$0F` string, ends at NUL |
| PRINTN | `$E403` | `$0E`/`$0F` buffer, `$14`/`$15` length |
| MCOPY | `$E406` | `$16`/`$17` source, `$18`/`$19` destination, `$14`/`$15` length |
| MFILL | `$E409` | `$18`/`$19` destination, `$14`/`$15` length, A value |

The pointer and length slots are the ones WRAP and HLINE use. Alternative: move the old table to make room; rejected because its addresses are published.

### NUL-terminated strings first, a length as the second form

Text has to be scanned anyway to find Return, Backspace, Tab and line feed. All of them, and NUL, are below `$0E`, so one compare finds both the end of the string and the next control character, at about 14 cycles a byte. A length word would therefore save nothing for text, would cost two bytes a string, and would not match C, WRAP or the existing strings. Buffers do need a length, since `write()` gets one and its data may hold NUL, so PRINTN takes it in zero page, not in front of the data.

### How a run prints

PRINT scans to the next byte below `$0E`, the right edge or the end of the string. It then stashes the glyphs with one command and fills the colors with `$26` with another. The first write with the row at 24 scrolls, and column 80 becomes column 0 of the next row, as in CHROUT. A byte below `$0E` goes to COUT, with line feed changed to Return. A cursor column past 79 also goes to COUT, one byte at a time. When output is redirected, the bytes go to `STDPUT` one at a time.

This makes PRINT equal to a COUT loop, except for line feed, which COUT writes as a glyph. A test compares the two on random strings.

WRAP keeps its layout rules and sends each word, or the part that fits, through the same run routine.

### CHROUT

A 24-entry table of row offsets replaces the shifts and adds, and the length and bank are set once for both writes. X and Y are kept, because the monitor and programs rely on that. The estimate is 130 cycles.

### Commands 5 to 8

| Command | Name | Does |
|---|---|---|
| `$05` | main move | `MMLEN` bytes from main `MMMAIN` to main `MMDST`, overlap-safe |
| `$06` | main fill | `MMFILL` to `MMLEN` bytes from main `MMMAIN` |
| `$07` | rectangle | `MMROWS` rows of `MMLEN` bytes, `MMBANK`/`MMOFF` to `MMDBANK`/`MMDST` |
| `$08` | keyed rectangle | the same, skipping bytes equal to `MMKEY` |

New registers: `MMROWS` `$0860`, `MMSSTR` `$0861`/`$0862` (source stride), `MMDSTR` `$0863`/`$0864` (destination stride), `MMKEY` `$0865`.

- They get their own slot because they need six bytes and the old slot has four. Reusing `MMMAIN` or `MMFILL` would fit but give registers two meanings.
- New commands, rather than a mode bit, leave commands 0–4 as they are.
- Only commands 7 and 8 read `MMBANK` 0 as main memory, as the source. Commands 0–4 still refuse bank 0. Sprites and pictures in a program can then be drawn without a stash, and HCHAR uses it. The destination must be bank 1–3, so rectangles need no ROM or I/O check.
- Main move and fill ignore the bank registers, and drop bytes aimed at the I/O page or ROM, as fetch does.
- Clipping stays with the caller, who adjusts the offset, width and rows.

### HCHAR

HCHAR expands each font row into 8 bytes of zero-page scratch and draws it as a one-row rectangle from main memory, with the width clipped at column 320. When clear pixels are left alone it uses the keyed command, with a key that differs from the ink. It stays inside its documented scratch, `$00`–`$08` and `$1E`–`$22`.

### The train

`xmas` keeps its picture of the train on page 2 and replaces the 38-copy loop with one unkeyed rectangle. The band is plain snow, so the picture does not change and a see-through color is not needed there.

### Hardware

In `docs/hardware.md` the engine gains a row counter, two stride adders and a byte comparator. A keyed copy takes two cycles a byte, like copy. Overlapping rectangles in one bank are defined only for equal strides, so the engine can run backward from the last byte.

## Risks / Trade-offs

- [Programs that pace themselves by printing or HCHAR run faster] → run every example's test, and check `orbits` and `clock`, which draw with the hires font.
- [The scan reads through the CPU window, but the copy reads main memory, so a string at `$2000`–`$9FFF` prints wrong while RAMRD is on] → document it at the entries, as SETPAL does; vi keeps its data outside the window.
- [About 1 KB of ROM is used before prebuilt images freeze the layout] → pin the new free size in `rom/free_test.go`; about 3,000 bytes stay free.
- [The simulator charges no cycles for the copy, so real hardware gains less] → `docs/hardware.md` states the stall.
