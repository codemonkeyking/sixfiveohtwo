# Hardware design

How the machine could be built from real chips. This is a paper design: it checks that the memory map in [memory-map.md](memory-map.md) ([ADR 0064](adr/0064-rom-above-d000.md), [ADR 0067](adr/0067-aux-video-banks.md), [ADR 0099](adr/0099-file-device.md)) is not hostile to hardware, before prebuilt ROM images and new I/O-page devices freeze it. The decision is [ADR 0103](adr/0103-hardware-design.md).

**Result: no byte range has to move.** The findings are in [Findings](#findings).

## Two boards

- **CPU board**, classic parts: an NMOS 6502 (the simulator models NMOS decimal mode, so not a 65C02), a 64K×8 SRAM for main memory, a 16KiB flash or EPROM for `$D100`–`$FFFF`, two GALs for decode and banking, and two small latches.
- **Video and DMA board**: one small FPGA (about 5k LUTs, a few block RAMs), a 256K×8 10 ns SRAM holding banks 1–3, and a resistor DAC or video DAC for VGA. The FPGA holds the memory manager, the palette, the line buffers, the alpha blend and the video timing.

A bridge microcontroller behind the I/O page serves what the simulator gets from the host: the file device (`$D0C0`, an SD card with a FAT driver), the standard-I/O port (`$D0A0`, a UART), the keyboard (PS/2 into the key latch), and the clock (`$D0B0`, an RTC chip).

## Address decoding

Main memory is the CPU's own RAM below `$D000`. Everything from `$D000` up is not RAM, so a 64K chip wastes its top 12KiB; that is acceptable and makes "stores to ROM are ignored" free: ROM has no write line and the RAM select is off.

```mermaid
flowchart LR
  a["A15–A8, R/W"] --> g1["GAL 1: decode"]
  g1 -- "MAIN_CS" --> ram["64K×8 SRAM"]
  g1 -- "ROM_CS" --> rom["16KiB ROM, A13–A0"]
  g1 -- "IO_CS ($D0xx)" --> io["I/O page"]
  io --> sw["74HC259: RAMRD, RAMWRT, PAGE2"]
  io --> bs["74HC273: BANKSEL"]
  io --> mm["FPGA: memory manager, devices"]
```

With `H = A15·A14`:

| Select | Equation | Range |
|---|---|---|
| `MAIN_CS` | `!(H·(A13 + A12)) · !WINDOW` | `$0000`–`$CFFF`, except while the window is on |
| `IO_CS` | `H·!A13·A12·!(A11+A10+A9+A8)` | `$D000`–`$D0FF` |
| `ROM_CS` | `H·(A13 + A12·(A11+A10+A9+A8))` | `$D100`–`$FFFF` |

A 16KiB part on A13–A0 covers `$C000`–`$FFFF`; its first 4.25KiB are never selected. The I/O page splits into sixteen 16-byte slots by A7–A4 (one 74HC138 or a few GAL terms). A load from an unclaimed I/O address must read `$00` as in the simulator, so the GAL enables a zero driver on the data bus instead of leaving it open.

## The window and BANKSEL

`$2000`–`$9FFF` is 32KiB but not 32KiB-aligned: A15–A13 run `001` through `100`. Window address `A` maps to bank offset `(A − $2000) + 32768·half`. Subtracting `$2000` is a two-bit decrement of A14–A13 and a zero in A15, which is a few GAL terms, not a chip.

```mermaid
flowchart LR
  cpu["CPU address, R/W"] --> win{"window? A in $2000–$9FFF, RAMRD (read) or RAMWRT (write), BANKSEL bank ≠ 0"}
  win -- "no" --> main["main SRAM"]
  win -- "yes" --> aux["bank SRAM: bank-1 → A17–A16, half → A15, (A14–A13)−1, A12–A0"]
```

- `WINDOW = RAMRD·R/W + RAMWRT·!R/W`, ANDed with `A in $2000–$9FFF` and `BANKSEL[1:0] ≠ 0`. It turns `MAIN_CS` off and the bank SRAM on.
- RAMRD, RAMWRT and PAGE2 are set by stores only (`$D003`, `$D005`, `$D055` set; `$D002`, `$D004`, `$D054` clear): a 74HC259 with A0 as data and A3–A1 as the address, enabled by an I/O store (R/W low). A load never flips a switch, as in the simulator.
- `BANKSEL` (`$D070`) is a 74HC273. Reset must give `$02`, and a 273 clears to `$00`, so bit 1 is stored inverted (a spare gate on the way in and out).
- Banks 1–3 are three quarters of a 256K×8 chip: `A17–A16 = bank − 1`.

## Memory manager

The twelve registers at `$D080`–`$D08B` (a 16-byte slot) and the five commands become a DMA engine in the FPGA: three 16-bit address counters (main, source offset, destination offset), a 16-bit length counter, bank registers, and a direction flag so `move` stays overlap-safe (count down when the destination is above the source).

- **At once, no added cycles.** The simulator adds none; hardware cannot. After the store to `MMCMD`, the FPGA drops `RDY`. A 6502 ignores `RDY` on write cycles, and the store is the last cycle of its instruction, so the CPU stalls at the next opcode fetch. The engine takes the memory buses through a mux. Software sees the same thing as in the simulator (the command is done before the next instruction) and only the wall clock differs, so no busy flag is needed.
- **Speed.** Fill writes one byte per cycle. Stash and fetch use both SRAMs at once, one byte per cycle. Move and bank-to-bank copy read and write the same chip, two cycles per byte: a 64000-byte page copy is 128k cycles, about 0.13 s at 1 MHz and 10 ms at 14 MHz.
- **Refusals.** `MMBANK` and `MMDBANK` outside 1–3, and unknown commands, set the result `$FF` and start nothing. Fetch must not write `$D000`–`$FFFF`: the engine gates its write strobe on main addresses at or above `$D000`. That gate matters, because a stray write at `$D0xx` would otherwise set a soft switch.
- Offsets wrap at 16 bits within the bank and main addresses at 16 bits: free with 16-bit counters.

## Video RAM

Video reads share the bank SRAM with the CPU window and the DMA engine, so main-memory code never stalls for video.

- **Line buffers.** Per scan line the FPGA bursts 320 bytes from each hires page (640 bytes) into block RAM and scans out from there. At 10 ns that is about 6.4 µs of a 31.8 µs VGA line (20%). A window or DMA access waits out a burst.
- **Palette.** Bank 1 `$1300`–`$16FF` is 256 RGBA entries and the alpha blend needs two lookups per pixel, so the FPGA keeps a 1KiB shadow in dual-port block RAM. It snoops every write to that range, from the CPU window or from the DMA engine (a fill or fetch into `$1300` must update it too).
- **Text mode.** Glyph and color planes come from bank 1 as today. Glyph shapes come from a character-generator ROM in the FPGA; the 8×8 hires font at bank 1 `$F800`–`$FAFF` is plain RAM data for `HCHAR`.
- **Blend.** Page 1 over page 2 by palette alpha is two palette reads and a multiply per pixel at about 12.6 MHz, which fits a small FPGA.
- **Unused bytes.** Banks 2 and 3 use 64000 of 65536 bytes; the last 1536 bytes of each stay plain RAM (mcc and vi already use bank 2 and 3 for data).

## I/O page slots

Free 16-byte slots, which new devices should take whole:

| Slot | Today | Planned |
|---|---|---|
| `$D000` | RAMRD, RAMWRT, status (`$D002`–`$D01C`) | |
| `$D020`, `$D030`, `$D040` | free | |
| `$D050` | PAGE2 `$D054`/`$D055` | |
| `$D060` | free | |
| `$D070` | BANKSEL | |
| `$D080` | memory manager `$D080`–`$D08B` | |
| `$D090` | free | timer and IRQ |
| `$D0A0` | standard I/O | |
| `$D0B0` | real-time clock `$D0B0`–`$D0B7` | |
| `$D0C0` | file device | |
| `$D0D0` | free | sound |
| `$D0E0` | free | joystick and mouse |
| `$D0F0` | free | serial |

`/dev` entries (`/dev/null`, `/dev/zero` and the rest) are paths in the file device, not registers, so they take no slot. The timer needs an IRQ line from the FPGA into the CPU's `IRQ` pin (open drain); the ROM vectors at `$FFFA` stay where they are.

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
| Bridge microcontroller, SD slot, RTC, UART, PS/2 | 1 set |

## Findings

1. **No range moves.** I/O at `$D000`, ROM from `$D100` and the `$2000`–`$9FFF` window all decode in a few GAL terms. The misaligned window costs a two-bit decrement, not a chip.
2. **Freeze the ROM layout when ready.** One 16KiB part holds `$D100`–`$FFFF` as a single image; nothing in the map needs to shift first. Prebuilt images can go ahead.
3. **Planned devices fit the I/O page.** Four free slots take the timer, sound, joystick and serial devices; each stays within 16 bytes.
4. **The memory manager stalls the CPU.** Keep "done before the next instruction"; do not add a busy flag. Cycle counts differ from the simulator by the stall.
5. **Use NMOS parts or an FPGA core.** A 65C02 differs in decimal mode and has more opcodes than the 151 the simulator implements.
6. **Palette writes need a snoop.** Any future DMA command that writes bank 1 must go through the same write path as the CPU window.
7. **Host-served devices need a bridge.** The file device, standard-I/O port, keyboard and clock become microcontroller services, so their register protocols are the contract; do not add commands that need host-side state beyond that.
