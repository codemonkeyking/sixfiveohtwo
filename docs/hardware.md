# Hardware design

How the machine could be built from real chips. This is a paper design for the memory map the simulator builds ([memory-map.md](memory-map.md)): I/O page at `$0800`–`$09FF`, programs from `$0A00`, ROM from `$D000` ([ADR 0105](adr/0105-io-page-low-and-rom-from-d000.md)). [Before and after](#before-and-after) lists what moved from the earlier map. The design checks that the map, the `BANKSEL` window and the memory manager ([ADR 0064](adr/0064-rom-above-d000.md), [ADR 0067](adr/0067-aux-video-banks.md), [ADR 0099](adr/0099-file-device.md)) are not hostile to hardware, before prebuilt ROM images and new I/O-page devices freeze them. The decisions are [ADR 0103](adr/0103-hardware-design.md) and [ADR 0104](adr/0104-hardware-design-follows-the-memory-map.md).

**Keep this document in step with the memory map.** Any change to ROM, RAM, I/O-page or bank ranges updates it, and its slides, in the same change ([AGENTS.md](../AGENTS.md)).

**Result: the revised map decodes with fewer terms than the earlier map.** The findings are in [Findings](#findings).

## Two boards

- **CPU board**, classic parts: an NMOS 6502 (the simulator models NMOS decimal mode, so not a 65C02), a 64K×8 SRAM for main memory, a 16KiB flash or EPROM for `$D000`–`$FFFF`, two GALs for decode and banking, and two small latches.
- **Video and DMA board**: one small FPGA (about 5k LUTs, a few block RAMs), a 256K×8 10 ns SRAM holding banks 1–3, and a resistor DAC or video DAC for VGA. The FPGA holds the memory manager, the palette, the line buffers, the alpha blend and the video timing.

A bridge microcontroller behind the I/O page serves what the simulator gets from the host: the file device (slot `$08C0`, an SD card with a FAT driver; it keeps a position for each of the four handles, which reads move and seek sets, [ADR 0130](adr/0130-segments-in-the-image-file.md)), the standard-I/O port (`$08A0`, a UART), the keyboard (PS/2 into the key latch), and the clock (`$08B0`, an RTC chip).

## Address decoding

Main memory is the CPU's own 64K SRAM. One hole is never selected: the I/O page at `$0800`–`$09FF` (512 bytes). From `$D000` up the ROM answers loads, and stores are ignored for free, as ROM has no write line and the RAM select is off. Two bits change that ([ADR 0158](adr/0158-ram-under-the-rom.md)): `LCRD` selects the RAM instead of the ROM for reads, and `LCWR` for writes, so the 12KiB of the chip that lay idle are of use.

```mermaid
flowchart LR
  a["A15–A9, R/W"] --> g1["GAL 1: decode"]
  g1 -- "MAIN_CS" --> ram["64K×8 SRAM"]
  g1 -- "ROM_CS ($D000+)" --> rom["16KiB ROM, A13–A0"]
  g1 -- "IO_CS ($0800–$09FF)" --> io["I/O page"]
  io --> sw["74HC259: RAMRD, RAMWRT, PAGE2"]
  io --> bs["74HC273: BANKSEL"]
  io --> mm["FPGA: memory manager, devices"]
```

| Select | Equation | Range |
|---|---|---|
| `HIGH` | `A15·A14·(A13 + A12)` | `$D000`–`$FFFF` |
| `ROM_CS` | `HIGH · R/W · !LCRD` | the same, for reads |
| `IO_CS` | `!A15·!A14·!A13·!A12·A11·!A10` | `$0800`–`$09FF` |
| `MAIN_CS` | `!HIGH · !IO_CS · !WINDOW + HIGH · (R/W · LCRD + !R/W · LCWR)` | the rest, except while the window is on, and the RAM under the ROM |

A 16KiB part on A13–A0 covers `$C000`–`$FFFF`; its first 4KiB are never selected, so the 12KiB of ROM sits at the top of the part. The I/O page splits into 32 slots of 16 bytes by A8–A4 (one 74HC138 plus A8, or a few GAL terms). A load from an unclaimed I/O address must read `$00` as in the simulator, so the GAL enables a zero driver on the data bus instead of leaving it open.

## The window and BANKSEL

`$2000`–`$9FFF` is 32KiB but not 32KiB-aligned: A15–A13 run `001` through `100`. Window address `A` maps to bank offset `(A − $2000) + 32768·half`. Subtracting `$2000` is a two-bit decrement of A14–A13 and a zero in A15, which is a few GAL terms, not a chip.

```mermaid
flowchart LR
  cpu["CPU address, R/W"] --> win{"window? A in $2000–$9FFF, RAMRD (read) or RAMWRT (write), BANKSEL bank ≠ 0"}
  win -- "no" --> main["main SRAM"]
  win -- "yes" --> aux["bank SRAM: bank-1 → A17–A16, half → A15, (A14–A13)−1, A12–A0"]
```

- `WINDOW = RAMRD·R/W + RAMWRT·!R/W`, ANDed with `A in $2000–$9FFF` and `BANKSEL[1:0] ≠ 0`. It turns `MAIN_CS` off and the bank SRAM on.
- RAMRD, RAMWRT, the two switches of the RAM under the ROM and PAGE2 are set by stores only (page offsets `$03`, `$05`, `$09`, `$0B`, `$55` set; `$02`, `$04`, `$08`, `$0A`, `$54` clear; `$0803` and so on): a 74HC259 with A0 as data and A3–A1 as the address, enabled by an I/O store (R/W low). PAGE2 has the A3–A1 of RAMWRT, so A6 takes the place of A3 in the address of the latch while A6 is high. A load never flips a switch, as in the simulator.
- `BANKSEL` (page offset `$70`, `$0870`) is a 74HC273. Reset must give `$02`, and a 273 clears to `$00`, so bit 1 is stored inverted (a spare gate on the way in and out).
- Banks 1–3 are three quarters of a 256K×8 chip: `A17–A16 = bank − 1`.

## Memory manager

The twelve registers at page offsets `$80`–`$8B` (`$0880`–`$088B`, a 16-byte slot) and its commands become a DMA engine in the FPGA: three 16-bit address counters (main, source offset, destination offset), a 16-bit length counter, bank registers, and a direction flag so `move` stays overlap-safe (count down when the destination is above the source).

- **At once, no added cycles.** The simulator adds none; hardware cannot. After the store to `MMCMD` (`$0887`), the FPGA drops `RDY`. A 6502 ignores `RDY` on write cycles, and the store is the last cycle of its instruction, so the CPU stalls at the next opcode fetch. The engine takes the memory buses through a mux. Software sees the same thing as in the simulator (the command is done before the next instruction) and only the wall clock differs, so no busy flag is needed.
- **Speed.** Fill writes one byte per cycle. Stash and fetch use both SRAMs at once, one byte per cycle. Move and bank-to-bank copy read and write the same chip, two cycles per byte: a 64000-byte page copy is 128k cycles, about 0.13 s at 1 MHz and 10 ms at 14 MHz.
- **Main memory and rectangles** ([ADR 0116](adr/0116-block-copy-and-print.md)). Commands 5 and 6 move and fill main memory, 7 and 8 copy a rectangle, and 8 leaves out one color. Six more registers sit in the slot at page offset `$60` (`$0860`–`$0865`, with command 9's at `$0866`): `MMROWS`, `MMSSTR`, `MMDSTR` and `MMKEY`. The engine gains an 8-bit row counter, two 16-bit stride adders that step the row addresses, and a byte comparator that holds off the write strobe when the byte equals `MMKEY`. A source stride of 0 must read the same row again for every row: the kernal's FRECT fills one row and copies it down that way ([ADR 0118](adr/0118-hires-shapes.md)). A main move takes two cycles a byte, as does a rectangle within the bank SRAM (from main memory, one), and a skipped byte costs as much as a written one. Overlapping rectangles are defined only for equal strides, so the engine can start at the last byte and count down, as `move` does.
- **Packed pixels** ([ADR 0119](adr/0119-packed-sprites.md)). Command 9 reads 4-bit pixels and writes bytes. The engine latches each source byte, a mux picks a nibble, `MMPAL` (`$0866`) supplies the upper four data bits, and a zero test on the nibble holds off the write strobe. The source counter runs in half bytes, up or down, so a row can start at either nibble and be read right to left. One read serves two pixels, so a 16×16 sprite takes 128 reads and 256 writes, 384 cycles, against 512 for the same picture in whole bytes.
- **Refusals.** `MMBANK` and `MMDBANK` outside 1–3, and unknown commands, set the result `$FF` and start nothing. For rectangles, `MMBANK` 0 is main memory and is allowed. Fetch, main move and main fill must not write ROM or the I/O page, so the engine gates its write strobe on main addresses at or above `$D000`, unless `LCWR` is on, and in `$0800`–`$09FF`. Its reads there follow `LCRD`. The revised map puts the I/O page inside RAM, so the gate has two ranges where today's has one (two comparators in the FPGA). It matters: a stray write there would set a soft switch or start another command.
- Offsets wrap at 16 bits within the bank and main addresses at 16 bits: free with 16-bit counters.

## Video RAM

Video reads share the bank SRAM with the CPU window and the DMA engine, so main-memory code never stalls for video.

- **Line buffers.** Per scan line the FPGA bursts 320 bytes from each hires page (640 bytes) into block RAM and scans out from there. At 10 ns that is about 6.4 µs of a 31.8 µs VGA line (20%). A window or DMA access waits out a burst.
- **Palette.** Bank 1 `$1300`–`$16FF` is 256 RGBA entries and the alpha blend needs two lookups per pixel, so the FPGA keeps a 1KiB shadow in dual-port block RAM. It snoops every write to that range, from the CPU window or from the DMA engine (a fill or fetch into `$1300` must update it too).
- **Text mode.** Glyph and color planes come from bank 1 as today. Glyph shapes come from a character-generator ROM in the FPGA; the 8×8 hires font at bank 1 `$F800`–`$FAFF` is plain RAM data for `HCHAR`. The OS shell also keeps its command queue at bank 1 `$F000`–`$F501` ([ADR 0106](adr/0106-shell-queue-in-bank-1.md)), its stage list at `$FC00`, its second part at `$1700`–`$1EFF` while a program runs ([ADR 0144](adr/0144-second-part-of-the-shell.md)), its history, variables and scripts at `$0000`–`$03FF`, `$1F00`–`$1FFF` and `$F502`–`$F7FF` ([ADR 0145](adr/0145-shell-comforts.md)), its fourth and third part and what is left of a line at `$DE00`–`$EAFF` ([ADR 0156](adr/0156-quotes-and-lists.md), [ADR 0185](adr/0185-blocks-in-the-shell.md)), the arguments of scripts and the word for `$_` at `$EB00`–`$EFFF` ([ADR 0152](adr/0152-special-parameters-of-the-shell.md)), and the names `ls` lays out at `$7800`–`$B7FF` ([ADR 0127](adr/0127-ls-in-columns.md)); all are plain RAM, so they need no hardware. When Ctrl+C or a crash stops a program, the host writes the text at `$0400` and the exit status at `$AD` before it enters the shell; here an interrupt handler has to write both. The 32 sprites at `$2000`–`$2FFF` and the 64 turned pictures at `$3000`–`$77FF` ([ADR 0120](adr/0120-turned-sprites.md)) are plain RAM too: the memory manager draws them onto a page, and the display does not know them. The CPU does the turning, a byte at a time through the memory manager, so it needs no logic of its own; SPRTURN also relies on the manager's registers reading back what was stored.
- **Blend.** Page 1 over page 2 by palette alpha is two palette reads and a multiply per pixel at about 12.6 MHz, which fits a small FPGA.
- **Unused bytes.** Banks 2 and 3 use 64000 of 65536 bytes; the last 1536 bytes of each stay plain RAM (mcc and vi already use bank 2 and 3 for data).

## I/O page slots

The page is 512 bytes: 32 slots of 16 bytes. **Registers keep their low bytes** (ADR 0105), so the lower 256 bytes are laid out as the old `$D0xx` page and the upper 256 bytes (`$0900`–`$09FF`, sixteen slots) are the extra room. Free slots, which new devices should take whole:

| Slot | Built | Planned |
|---|---|---|
| `$0800` | RAMRD, RAMWRT, the RAM under the ROM `$0808`–`$080B`, status (`$0811`–`$081C`) | |
| `$0820`, `$0830`, `$0840` | free | |
| `$0850` | PAGE2 `$0854`/`$0855` | |
| `$0860` | memory manager rectangles `$0860`–`$0866` | |
| `$0870` | BANKSEL | |
| `$0880` | memory manager `$0880`–`$088B` | |
| `$0890` | interval timer `$0890`–`$0899` | |
| `$08A0` | standard I/O | |
| `$08B0` | real-time clock `$08B0`–`$08B7` | |
| `$08C0` | file device | |
| `$08D0` | DCC port `$08D0`–`$08D7` | |
| `$08E0` | joystick and mouse `$08E0`–`$08EC` | |
| `$08F0` | serial `$08F0`–`$08F3` | |
| `$0900`–`$0930` | sound, a slot for each voice and one shared | |
| `$0940` | sound, the sample channel | |
| `$0950`–`$09F0` | free | spare, 11 slots |

`/dev` entries (`/dev/null`, `/dev/zero` and the rest) are paths in the file device, not registers, so they take no slot. The timer ([ADR 0113](adr/0113-interval-timer-and-irq.md)) is a down counter in the FPGA, clocked by the CPU clock, with its registers at `$0890`–`$0899`. It drives the CPU's `IRQ` pin (open drain); the ROM holds `$EFA0` at `$FFFE`, and the handler there jumps through the timer's vector register. A store to `TMRHALT` drops `RDY` until the next tick, as the memory manager does for its commands.

The joystick and mouse port ([ADR 0157](adr/0157-joystick-and-mouse.md)) needs a 74HC244 for a joystick of five switches with pull-ups, inverted, as the registers read 1 for pressed, and a latch for each switch that a store to `JOYHIT` clears. A mouse sends steps, not places, so the bridge microcontroller adds them up, keeps the pointer inside the picture (`MOUON` is then always 1), divides it into a text cell, and hands the FPGA the five bytes, which a load of `MOUX` captures. It adds up the steps of the wheel for `MOUWHL` too, and while `MOUTYPED` is set in `MOUCTL` ([ADR 0188](adr/0188-mouse-in-vi-and-gamepads.md)) it sends the key `$1D` for a click or a turn, as if it came from the keyboard. The FPGA has to draw a pointer, which the simulator leaves to the host's window system. `JOYCTL` means nothing here, where the joystick has no keys: it is one bit that reads back.

The serial port ([ADR 0160](adr/0160-serial-port.md)) is a 6551 with its two register-select pins on A1–A0, a 1.8432 MHz crystal, and a level shifter to an RS-232 or USB connector. A program then has to set the baud rate in `SERCTL` and the parity and DTR in `SERCMD`, which the simulator ignores, and its `IRQ` pin stays unconnected. A 6551 holds one byte, so at 19,200 baud a program has 520 cycles to take it; the simulator's line never loses one. `SERSTAT` bits 5 and 6 are the pins DCD and DSR, which a USB bridge can drive.

The DCC port ([ADR 0201](adr/0201-a-port-to-a-model-railroad.md)) is a microcontroller of its own, as it must not miss a bit while the bridge reads its card. An optocoupler brings it the signal of the track, 5 to 9 ms a packet, and it measures the half bits: about 58 µs for a 1 and 100 µs for a 0. It keeps the state of 2,040 turnouts in 510 bytes, two bits each, and offers one event at a time through eight latched registers. What it sends goes to a booster through a level shifter. For LocoNet, which `six` reads through a USB interface, it would need the circuit of that bus, a 16,660 baud line with one wire for both ways; `DCCTELLS` says which of the two is built. **The rails never connect to the board directly.**

The sound device ([ADR 0121](adr/0121-c64-like-sound.md)) is a block in the FPGA: three phase accumulators, three envelope counters and one filter, stepped 352,800 times a second. At FPGA speed one multiplier, shared between the envelopes, the filter and the volume, does all of it in turn. The step a period stands for is a division, which the block works out after a store to a period register. The room (`SNDROOM`) is eight delay lines and three spreading stages, about 19,000 samples in all. That is some 38KiB at 16 bits, more than a small FPGA's block RAM, so it needs a share of an SRAM of its own or can be left out: programs sound the same, only drier. The result leaves on one pin as a delta-sigma bit stream, through an RC filter to a speaker or amplifier. It keeps sounding while the CPU waits, which the simulator does not. The ROM's beep at `$EFB0` is what a reset routine would call.

The sample channel ([ADR 0122](adr/0122-play-wav-files.md)) is a queue of 8 KB, a down counter with 8 fractional bits for the sample period, and the shared multiplier for the level and the line between two samples. The queue is filled in two ways. A block from main memory comes through the memory manager's engine, which already reads that SRAM and holds `RDY` meanwhile, a cycle a byte. A file comes from the bridge microcontroller, which has the SD card and the file handles: `SMPFILE` tells it to keep the queue full from that file, over the link it shares with the FPGA, so the CPU and its bus take no part. The largest format is 176,400 bytes a second, and a full queue lasts 46 ms of it, so the bridge has to read the card ahead and serve file commands in between. For `SMPMP3` ([ADR 0126](adr/0126-play-mp3-files.md)) it also decodes: an MP3 is at most 40 KB a second from the card, takes some 30 KB of the bridge's RAM to decode, and fills the queue with 16-bit stereo, up to 192,000 bytes a second at 48,000 Hz. The bridge sets `SMPCTL` and `SMPPER` from the first frame, and `SMPBUSY` ends with the last sample it decodes, so it need not scan the file first as the simulator does. It has to be fast enough to decode as the sound plays, or have an MP3 decoder chip beside it. The queue shares the SRAM the room needs.

## Parts

| Part | Count |
|---|---|
| NMOS 6502, clock, reset supervisor | 1 |
| 64K×8 SRAM, 55 ns | 1 |
| 16KiB flash or EPROM | 1 |
| GAL22V10 | 2 |
| 74HC259, 74HC273, 74HC04 | 3 |
| Small FPGA with 3–4 block RAMs | 1 |
| 256K×8 SRAM, 10 ns | 1 |
| Video DAC or resistor ladder, VGA connector | 1 |
| Speaker or amplifier with an RC filter | 1 |
| Bridge microcontroller, SD slot, RTC, UART, PS/2 for keyboard and mouse | 1 set |
| Joystick connector, 74HC244, resistors | 1 set |
| Microcontroller, optocoupler and level shifter for DCC | 1 set |
| 6551 with crystal, level shifter and connector | 1 set |

## Before and after

| | Before (ADR 0064) | Built (ADR 0105) |
|---|---|---|
| I/O page | `$D000`–`$D0FF`, 256 bytes | `$0800`–`$09FF`, 512 bytes |
| Programs | `$0800`–`$1FFF` and up | `$0A00`–`$1FFF` and up |
| Monitor extension ROM | `$D100`–`$D9FF` | `$D000`–`$D8FF`, plus bank lines at `$E800`–`$EDFF` (ADR 0107) |
| OS shell ROM | `$DA00`–`$EFFF` | syscalls, boot stub and image loader (ADR 0108) at `$D900`–`$DF8D`; the shell itself is `/bin/sh` in RAM at `$BB00`–`$C7FF` (ADR 0110), and between programs also at `$C800`–`$CFFF` (ADR 0144) |
| ROM | `$D100`–`$FFFF` | `$D000`–`$FFFF` |
| ROM select | `H·(A13 + A12·(A11+A10+A9+A8))` | `A15·A14·(A13 + A12)`, and since ADR 0158 `R/W · !LCRD` |
| I/O select | `H·!A13·A12·!(A11+A10+A9+A8)` | `!A15·!A14·!A13·!A12·A11·!A10` |
| DMA write gate | one range | two ranges |

## Findings

1. **The revised map is cheaper to decode.** ROM select drops its "except the I/O page" term, and the I/O select is six inputs instead of eight. The `$2000`–`$9FFF` window is unchanged and still costs a two-bit decrement, not a chip.
2. **The ROM is one image.** `rom/rom.bin` ([ADR 0161](adr/0161-prebuilt-rom-image.md)) is what a programmer writes into the 16KiB part from offset `$1000`; the first 4KiB are never selected.
3. **Planned devices fit the I/O page.** The timer, the joystick and mouse port, the serial port and the DCC port took the four free slots from `$0890` up in the lower half. Sound has five slots in the upper half, where eleven are spare.
4. **The memory manager stalls the CPU.** Keep "done before the next instruction"; do not add a busy flag. Cycle counts differ from the simulator by the stall. Its write gate must cover the I/O page as well as ROM.
5. **Use NMOS parts or an FPGA core.** A 65C02 differs in decimal mode and has more opcodes than the 151 the simulator implements.
6. **Palette writes need a snoop.** Any future DMA command that writes bank 1 must go through the same write path as the CPU window.
7. **Host-served devices need a bridge.** The file device, standard-I/O port, keyboard and clock become microcontroller services, so their register protocols are the contract; do not add commands that need host-side state beyond that. Seek (ADR 0130) needs none: the bridge has the position of each handle already. A program that runs its code from the image file reads up to 16 KB at a call between two segments, 64 commands. The simulator does that at no cost but the loop; an SD card takes milliseconds, so such a program is slower on hardware unless its busy functions share a segment or a bank keeps them.
8. **The RAM under the ROM costs two latch bits and three product terms.** At a reset the 74HC259 clears, so the ROM is there for the vector. The host puts the ROM back when it stops a program; here an NMI or reset handler could not, as its vector would be in the RAM, so a reset must clear the latch.
9. **The design tracks the map.** Revisit this document whenever a range changes.

