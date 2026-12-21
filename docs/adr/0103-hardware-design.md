# 103. A paper hardware design settles the memory map

Date: 2026-12-21

## Status

Accepted

The I/O-page slot addresses and the ROM start were revised for the planned memory map in [ADR 0104](0104-hardware-design-follows-the-memory-map.md). The rest stands.

## Context

Prebuilt ROM images and new I/O-page devices (timer, sound, joystick, serial) would freeze the map in [memory-map.md](../memory-map.md). Nothing had checked that the map, the `BANKSEL` window and the memory manager could be built from real chips.

## Decision

- Keep the map unchanged. [docs/hardware.md](../hardware.md) shows a build: GALs decode RAM, I/O and ROM; latches hold RAMRD, RAMWRT, PAGE2 and `BANKSEL`; an FPGA runs the memory manager, palette shadow, line buffers and video; a bridge microcontroller serves the file device, standard I/O, keyboard and clock.
- Hardware stalls the CPU during memory-manager commands (`RDY`), which keeps the simulator's "done before the next instruction" rule. No busy flag is added.
- New devices take whole 16-byte slots in the I/O page: timer `$D090`, sound `$D0D0`, joystick and mouse `$D0E0`, serial `$D0F0`.
- The CPU stays NMOS, matching the simulator's decimal mode ([ADR 0057](0057-nmos-decimal-mode.md)).
- Any later change to ROM, RAM or bank ranges needs its own proposal.

## Consequences

- Prebuilt ROM images and the I/O-page devices can go ahead on the current map.
- The simulator and a real build differ in cycle counts around memory-manager commands.
- Palette writes from any new DMA command must update the video palette shadow.
- The design is on paper; no HDL, schematics or board exists.
