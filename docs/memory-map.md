# Memory map

The processor owns one 64KiB main array plus three 64KiB aux banks ([ADR 0067](adr/0067-aux-video-banks.md)). Addresses are 16-bit and wrap. Bank 1 is the text bank: glyphs at offset `$0400`–`$0B7F` (80×24), per-cell color indices at `$0B80`–`$12FF`, and 256 RGBA palette entries at `$1300`–`$16FF`, with the second part of the shell at `$1700`–`$1EFF` ([ADR 0144](adr/0144-second-part-of-the-shell.md)), 32 sprites at `$2000`–`$2FFF` ([ADR 0119](adr/0119-packed-sprites.md)), 64 turned pictures at `$3000`–`$77FF` ([ADR 0120](adr/0120-turned-sprites.md)), the 8×8 hires font at `$F800`–`$FAFF` ([ADR 0073](adr/0073-hires-font.md)) and `$0000`–`$03FF`, `$1F00`–`$1FFF`, `$DE00`–`$F7FF` and `$FC00`–`$FFFF` owned by the OS shell (its history, variables and scripts, [ADR 0145](adr/0145-shell-comforts.md), their arguments, [ADR 0152](adr/0152-special-parameters-of-the-shell.md), its command queue, [ADR 0106](adr/0106-shell-queue-in-bank-1.md), and its pipeline stage list, [ADR 0101](adr/0101-shell-parses-pipelines.md)). Banks 2 and 3 are hires pages 1 and 2 (320×200, 8bpp at `y×320+x`). Main `$0400`–`$07FF` is OS RAM and programs load at `$0A00`. The I/O page `$0800`–`$09FF` (512 bytes, registers at their old low bytes) holds the soft switches, `BANKSEL`, the memory manager, and the other devices, and `$D000`–`$FFFF` is ROM: processor stores there are ignored, and `L`, `A`, `RUN`, and `six` refuse files that write the I/O page or `$D000`–`$FFFF` ([ADR 0105](adr/0105-io-page-low-and-rom-from-d000.md), superseding the layout of [ADR 0064](adr/0064-rom-above-d000.md)). `six -root dir` boots the OS: the syscall table is in ROM at `$D900` ([ADR 0065](adr/0065-lightweight-os.md)) and the shell is `/bin/sh`, resident at `$BB00`–`$C7FF` ([ADR 0110](adr/0110-shell-in-bin.md)), with a second part at `$C800`–`$CFFF` between programs. What is used and what is free: [the memory review](review/memory.md).

How the map could be built from real chips: [hardware.md](hardware.md) ([ADR 0103](adr/0103-hardware-design.md), [ADR 0104](adr/0104-hardware-design-follows-the-memory-map.md)). Update it whenever this map changes.

## Main memory

```
$0000 ─┬─ $00FF   zero page (palette pointer `$0A`/`$0B`, RND seed `$0C`/`$0D`, cursor `$24`/`$25`/`$26`, key latch `$27`, VIDMOD `$28`, monitor and OS request `$93`, OS syscall arguments `$A0`–`$AF`, shell scratch `$40`–`$4C` and `$B0`–`$BF`, `register` variables of C `$60`–`$6F` ([ADR 0203](adr/0203-faster-code-from-mini-c.md)), C runtime `$C0`–`$FF` ([ADR 0071](adr/0071-cc65-c-programs.md)))
$0100 ─┼─ $01FF   hardware stack (S)
$0200 ─┼─ $02FF   monitor line buffer (from `$0280` vi's search text while vi runs)
$0300 ─┼─ $03FF   shell pipeline table, then the offsets of the words of a line (ADR 0128), while the shell runs; free RAM otherwise (vi yank buffer while vi runs, return addresses of overlays in C, ADR 0159)
$0400 ─┼─ $04FF   OS I/O buffer (IOBUF, 256-byte read/write blocks)
$0500 ─┼─ $05FF   OS current directory text (CWDBUF); the keys of a command while vi runs (ADR 0155)
$0600 ─┼─ $06FF   OS copy of the command line (ARGBUF; ARGPTR points here); the keys that `.` repeats while vi runs
$0700 ─┼─ $07FF   reserved for the OS: the shell's line while wildcards expand, the image loader's buffer, then `argv` of a C program (ADR 0128) or the vi path
$0800 ─┼─ $09FF   I/O page: RAMRD `$0802`/`$0803`, RAMWRT `$0804`/`$0805`, the RAM under the ROM `$0808`–`$080B`, status `$0811`–`$0814`/`$081C`, PAGE2 `$0854`/`$0855`, memory manager rectangles `$0860`–`$0866`, BANKSEL `$0870`, memory manager `$0880`–`$088B`, timer `$0890`–`$089F`, standard I/O `$08A0`–`$08A2`, file device `$08C0`–`$08CF`, DCC `$08D0`–`$08D7`, joystick and mouse `$08E0`–`$08EA`, serial `$08F0`–`$08F3`, sound `$0900`–`$094F`
$0A00 ─┼─ $1FFF   programs (default origin `$0A00`; /bin programs and vi load here)
$2000 ─┼─ $9FFF   main RAM for code and data; while RAMRD/RAMWRT is on, the window onto the `BANKSEL` bank
$A000 ─┼─ $BAFF   programs and data (C programs end at `$BB00`)
$BB00 ─┼─ $C7FF   the resident shell, /bin/sh (3,328 bytes; programs may not write it, ADR 0110)
$C800 ─┼─ $CFFF   C stack (2 KiB); while no program runs, the second part of the shell, fetched from bank 1 before every line (ADR 0144)
$D000 ─┼─ $D8FF   ROM: monitor extension (opcode tables, D listing, one-line assembler, CLS, cursor wait, names in a listing; ADR 0063, ADR 0187); free from `$D8CA`
$D900 ─┼─ $EEFF   ROM: OS syscalls (syscall and entry jump table `$D900`–`$D938`, cold entry `$D91E` loads /bin/sh; ADR 0065, ADR 0085, ADR 0110); `$DFD0`–`$E3FF` is the kernal's shape routines and their entries, OVAL `$E3F1`, RECT `$E3F4`, FRECT `$E3F7`, POLY `$E3FA` and FPOLY `$E3FD` (ADR 0118); `$E400`–`$E7FF` is its block entries, PRINT `$E400`, PRINTN `$E403`, MCOPY `$E406` and MFILL `$E409`, and their routines (ADR 0116), then the rest of FPOLY from `$E624`; `$E800`–`$EDFF` holds the monitor extension's `n/` bank-line routine (ADR 0107); `$E9C2`–`$EA78` holds helpers of the kernal's WAVPLAY and its entries, WAVPLAY `$EA73` and WAVSTOP `$EA76` (ADR 0122); `$EA79`–`$EDFF` is the kernal's sprite routines and their entries, TRNDRAW `$EDF1` and SPRTURN `$EDF4` (ADR 0120), SPRPUT `$EDF7`, SPRPLOT `$EDFA` and SPRDRAW `$EDFD` (ADR 0119); the image loader (ADR 0108) follows the syscalls, below `$DFD0`; its block buffer is `$0700`, and the hidden `/dev/image` serves a host-built image to it
$EF00 ─┼─ $EF9A   ROM: kernal HCHAR body (ADR 0073); `$EFA0`–`$EFAE` the IRQ handler (ADR 0113), `$EFB0`–`$EFC7` the power-on beep (ADR 0114, ADR 0121); free: `$EF33`–`$EF9F` and from `$EFC8` (ADR 0153) (the line stepping that LINE and POLY share is at `$EE00`, ADR 0076)
$F000 ─┼─ $F7FF   ROM: resident hex monitor (yield `$F7F0`; the kernal's WAVPLAY body from `$F69F`, ADR 0122; shared hex routines `HEXHI` `$F7C0`, `HEXLO` `$F7C3`, `HEXVAL` `$F7C6`, `TOUPPER` `$F7C9`, ADR 0109)
$F800 ─┤          ROM: kernal (see [kernal.md](kernal.md): FOVAL `$FF00`, UMUL `$FFB0`, SMUL `$FFB3`, UDIV `$FFB6`, SDIV `$FFB9`, USQRT `$FFBC`, HPLOT `$FFC9`, HLINE `$FFCC`, CHROUT `$FFD2`, RSCROLL `$FFD5`, SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, GETPAL `$FFE1`, RND `$FFE4`, RDKEY `$FD0C`, WAIT `$FCA8`, SYSSLOT `$FCD8` for the names of `ls` (ADR 0127), COUT `$FDED`, CLS `$FFE7`, SCROLL `$FFEA`, PLOT `$FFED`, BCOPY `$FFF0`, HCHAR `$FFF3` with its body at `$EF00`, LINE `$FFF6`)
$FFF2 ─┤
$FFFA ─┼─ $FFFF   IRQ/RESET/NMI vectors (not kernal code); `$FFFE` points at the IRQ handler `$EFA0`, the others are unused
```

## The RAM under the ROM

12 KB of RAM lie at `$D000`–`$FFFF` beside the ROM ([ADR 0158](adr/0158-ram-under-the-rom.md)). A store to `LCWRO` `$080B` lets stores write it, and one to `LCWRF` `$080A` has them ignored again. A store to `LCRDO` `$0809` lets loads read it, and one to `LCRDF` `$0808` brings the ROM back. `$0811` and `$0812` read `$80` while loads read it and while stores write it. The memory manager, the file device and the sample channel follow the switches. While loads read it there is no kernal, no syscall and no IRQ handler but the program's own, so turn that off before a call and before the program returns. Both are off when a program or GO has ended. `mcc` keeps its tables of functions and globals there.

## Aux banks

```
bank 1  text   $0000–$03FF OS history (8×128 bytes, ADR 0145) · $0400–$0B7F glyphs · $0B80–$12FF colors · $1300–$16FF palette · $1700–$1EFF second part of the shell (ADR 0144) · $1F00–$1FFF OS variables · $2000–$2FFF 32 sprites (16×16, 4bpp) · $3000–$77FF 64 turned pictures (24×24, 4bpp) · $7800–$B7FF names while `ls` runs (255 slots of 64 bytes, scratch otherwise, ADR 0127), and from $B400 what a program left at $B400 or $B800 while a part of the shell is there · from $4000 on the pictures of `<pics.h>` (ADR 0180) and $AE00–$DDFF fonts of `<text.h>` (ADR 0179), in a C program that uses them · $DE00–$E1FF fourth part of the shell (ADR 0185) · $E200–$E4FF its third part (ADR 0156) · $E500–$EAFF the rest of a line for the prompt, 4 scripts and the queue · $EB00–$EBFF last word of the previous command, for `$_` · $EC00–$EFFF arguments of the scripts (4×256 bytes, ADR 0152) · $F000–$F4FF OS command queue (16×80 bytes) · $F500–$F501 queue head and count · $F502 scripts running, $F503 blocks open · $F504–$F5FF, $FE04–$FEFF and $FF04–$FFFF the words of three loops (ADR 0185) · $F600–$F7FF their records (4×128 bytes) · $F800–$FAFF hires font · $FB00–$FBFF the command as it was typed, for a program that has to be built (ADR 0165) · $FC00–$FFFF OS stage list
bank 2  hires page 1   $0000–$F9FF  320×200 8bpp   (shown while PAGE2 is off, blended over page 2 by palette alpha; mcc's string literals, macro text and name tables, and overlay segments 4 and 5 from `$8000`, ADR 0091, ADR 0110)
bank 3  hires page 2   $0000–$F9FF  320×200 8bpp   (shown while PAGE2 is on, blended over page 1; vi's text buffer at `$0000`–`$7FFF` and its copy for undo above, ADR 0146; overlay segments 0–3, ADR 0091; segments 6–31 stay in the image file, ADR 0130)
```

The CPU reaches a bank two ways:

- **The window.** `BANKSEL` (`$0870`) bits 1–0 name the bank (0 = main) and bit 2 the 32KiB half. While RAMRD (reads) or RAMWRT (writes) is on, CPU `$2000`–`$9FFF` maps to that bank and half. Reset is `$02`, so RAMWRT alone still draws hires page 1. With `BANKSEL` `$01`, text bank glyphs appear at CPU `$2400`.
- **The memory manager** (`$0880`–`$088B`), which the kernal uses. Set `MMMAIN` (`$0880`/`$0881`), `MMOFF` (`$0882`/`$0883`), `MMBANK` (`$0884`), `MMLEN` (`$0885`/`$0886`), and for fill `MMFILL` (`$0888`) or for move or copy `MMDST` (`$0889`/`$088A`), and for copy `MMDBANK` (`$088B`), then store the command to `MMCMD` (`$0887`): 0 stash main → bank, 1 fetch bank → main (bytes aimed at `$D000`+ are dropped), 2 fill, 3 move within the bank (overlap-safe), 4 copy to bank `MMDBANK` (BCOPY at `$FFF0` uses it to copy a hires page). The command runs at once with no added cycles, the registers keep their values, and `MMCMD` reads `$00`, or `$FF` for a bank outside 1–3 or an unknown command.
- **Main memory and rectangles** (ADR 0116) are commands 5 to 9. 5 moves `MMLEN` bytes from main `MMMAIN` to main `MMDST` (overlap-safe) and 6 fills main memory at `MMMAIN`; both ignore the banks and drop bytes aimed at the I/O page or ROM. 7 copies a rectangle, `MMROWS` (`$0860`) rows of `MMLEN` bytes, from `MMOFF` in `MMBANK` to `MMDST` in `MMDBANK`, adding `MMSSTR` (`$0861`/`$0862`) and `MMDSTR` (`$0863`/`$0864`) after each row. `MMBANK` 0 reads main memory. 8 does the same but skips bytes equal to `MMKEY` (`$0865`), the see-through color. 9 reads 4-bit pixels, two a byte with the left one high, and writes each nonzero one as a byte with `MMPAL`'s palette row above it (ADR 0119). There `MMLEN` counts pixels, and `MMPAL` (`$0866`) holds the palette row in bits 7–4, bit 0 to start each row at the low nibble, and bit 1 to read right to left.
- **The interval timer** (`$0890`–`$089F`, ADR 0113): `TMRCTL` `$0890` (bit 0 run, bit 1 IRQ; a store with bit 0 restarts), `TMRSTAT` `$0891` (`$80` when expired; a store acknowledges), `TMRPER` `$0892`/`$0893` (period in cycles, 0 = 65536), `TMRCNT` `$0894`/`$0895` (ticks; the low load captures the high byte), `TMRHALT` `$0896` (a store halts until the next tick), `TMRVEC` `$0898`/`$0899` (IRQ handler). It resets when a program or GO ends.
- **The joystick and mouse port** (`$08E0`–`$08EF`, ADR 0157) reads `$00` without a window. `JOYSTK` `$08E0` has what is held (bits 0–4: up, down, left, right, fire) and `JOYHIT` `$08E1` what was pressed since the last store to it; `JOYCTL` `$08E2` bit 0 keeps the arrow keys and the space bar from being typed. `MOUBTN` `$08E4` (bits 0–2: left, right, middle; bit 7 on the picture) and `MOUHIT` `$08E5` are the same for the mouse, and `MOUX` `$08E6`/`$08E7` (0–319), `MOUY` `$08E8` (0–199), `MOUCOL` `$08E9` and `MOUROW` `$08EA` its place, which a load of `$08E6` captures. When a program or GO ends, `JOYHIT`, `JOYCTL` and `MOUHIT` are cleared. `MOUWHL` `$08EB` counts the rows that the wheel turned, and `MOUCTL` `$08EC` bit 0 has a click or a turn type the key `$1D` (ADR 0188).
- **The serial port** (`$08F0`–`$08F3`, ADR 0160): `SERDATA` `$08F0` sends a byte with a store and takes the next one with a load, `SERSTAT` `$08F1` has bit 3 while a byte is there, bit 4 while there is room, bit 5 while nobody is connected and bit 6 without a line; `SERCMD` `$08F2` and `SERCTL` `$08F3` only read back. A line comes with `six -serial`; without one `$08F1` reads `$70`.
- **The DCC port** (`$08D0`–`$08D7`, ADR 0201) tells what is new on a model railroad. `DCCSTAT` `$08D0` has bit 7 while an event is there, bit 6 without a line, bit 5 while nobody is connected, bit 4 while all is sent and there is room for more, and bit 3 when the line tells of the track power itself; a store takes the next event. `DCCKIND` `$08D1` is 1 for a turnout that moved, 2 for a stop of all engines and 3 for the track power, `DCCNUM` `$08D2`/`$08D3` the turnout and `DCCVAL` `$08D4` 1 when it is closed or the power is on. For a command, store `DCCNUM`, `DCCVAL` (bit 0 closed, bit 1 the output on), then `DCCCMD` `$08D5`: 1 moves a turnout, 2 stops all engines, 3 forgets all that was heard. It reads `$00`, or `$FF` when refused. `DCCCOUNT` `$08D6` counts good packets or messages and wraps, `DCCERRS` `$08D7` counts the others up to 255. A line comes with `six -dcc`; without one `$08D0` reads `$60`.
- **The sound device** (`$0900`–`$093F`, ADR 0121): three voices, a filter, a volume and a reverb; [kernal.md](kernal.md#sound--0900) describes the bits. Voice 1: `SNDCTL` `$0900`, `SNDDUTY` `$0901`, `SNDPER` `$0902`/`$0903`, `SNDAD` `$0904`, `SNDSR` `$0905`. Voices 2 and 3 have the same registers at `$0910` and `$0920`. Shared: `SNDVOL` `$0930`, `SNDFLT` `$0931`, `SNDCUT` `$0932`/`$0933`, `SNDRES` `$0934`, `SNDROOM` `$0935` (reverb). Registers read back as stored; other addresses read `$00`. When a program or GO ends they return to their power-on values: volume 15, pulse widths `$80`, `SNDSR` `$F0`, the rest 0.
- **The sample channel** (`$0940`–`$094F`, ADR 0122) plays recorded sound beside the voices: `SMPCTL` `$0940` (run, 16-bit, stereo; bit 7 reads 1 while samples are left), `SMPVOL` `$0941`, `SMPPER` `$0942`/`$0943` (1/256 cycles a sample), `SMPPTR` `$0944`/`$0945` and `SMPLEN` `$0946`/`$0947` (a block in main memory), `SMPCMD` `$0948` (1 queue the block, 2 drop everything, 3 play an open file, 4 play an open MP3 file and set `SMPCTL` and `SMPPER` for it, ADR 0126; reads `$00`, or `$FF` when refused), `SMPLEFT` `$0949`/`$094A` (queued block bytes left, of 8,192), `SMPHND` `$094B` and `SMPSIZE` `$094C`–`$094F` (the file's handle and the bytes to play). The device takes the file from its handle and plays it with no more help and no cycles. It resets with the voices, with `SMPVOL` 15.
- **The file device** (`$08C0`–`$08CF`, ADR 0099): set `FILEPTH` (path), `FILEBUF` (buffer), `FILECNT`, `FILEHND` and `FILEMOD`, then store a command (1 open, 2 read, 3 write, 4 close, 5 close-all, 6 readdir, 7 chdir, 8 mkdir, 9 getcwd, 10 remove, 11 rename, 12 stat, 13 seek) to `FILECMD`; `FILEERR` reads 0 or the errno, `FILEDIR` and `FILESIZ` the entry. Seek takes the position of the next read, 24 bits, in `FILESIZ` ([ADR 0130](adr/0130-segments-in-the-image-file.md)). A command runs at once, moves at most 256 bytes, and drops bytes aimed at `$D000`+. Without a mounted root it fails with `ENOSYS`. The syscall stubs call it.
- **The standard-I/O port** (`$08A0`–`$08A2`, ADR 0068), served while the OS shell has a root mounted. `$08A0` reads bit 7 when CHROUT/COUT output goes to a file and bit 6 when RDKEY input comes from one; a store sets the hold bit (bit 0), which sends both back to the screen and keyboard. A store to `$08A1` writes a byte (CR as LF); a load from `$08A2` reads one (LF as CR, `$04` at the end). It reads `$00` with no root.

The monitor shows a bank with an Apple IIgs-style prefix: `1/400.44F` dumps text bank glyphs, `2/0` examines hires page 1, `3/0: 0F` deposits into hires page 2, and `0/` is main memory.

```mermaid
flowchart TB
  subgraph main["64KiB main memory"]
    direction TB
    zp["$0000–$03FF zero page, stack, line buffer"]
    os["$0400–$07FF OS buffers"]
    prog["$0A00–$CFFF programs and data ($2000–$9FFF window)"]
    io["$0800–$09FF I/O page, BANKSEL, memory manager"]
    rom["$D000–$FFFF ROM: extension, shell, monitor, kernal"]
    zp --> os --> io --> prog --> rom
  end
  subgraph aux["aux banks"]
    b1["bank 1 text: glyphs, colors, palette, sprites, turned pictures"]
    b2["bank 2 hires page 1"]
    b3["bank 3 hires page 2"]
  end
  prog -- "window (BANKSEL)" --> aux
  io -- "memory manager" --> aux
```

## Planes

All offsets are in the text bank. Index of row `r`, column `c` is `(r × 80) + c`. Glyph `$0400 + index`. Color byte `$0B80 + index` is `(fg << 4) | bg`. Each of `fg` and `bg` is 0–15 and names palette slot `$1300 + (n × 4)` as `[R][G][B][A]`.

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

`writeString` and `fillCells` throw before writing if the run would pass row 23 column 79. `computer.New` fills text bank `$1300`–`$133F` with CGA-like defaults and leaves `$1340` unchanged. SETPAL writes one slot; GETPAL reads one.
