# Design

## Context

Per `docs/memory-map.md` and ADRs 0064, 0067 and 0099: 64KiB main with I/O at `$D000`–`$D0FF` and ROM at `$D100`–`$FFFF` (stores ignored); three 64KiB aux banks (text, two 320×200 8bpp hires pages); `BANKSEL` at `$D070` plus RAMRD/RAMWRT remap `$2000`–`$9FFF` to a bank half; a memory manager at `$D080`–`$D08B` runs stash, fetch, fill, move and copy at once with no added cycles; hires pages are blended by palette alpha.

## Goals / Non-Goals

**Goals:**
- Show a plausible chip-level build of the current map: decode, banking, memory manager, video.
- Find where the simulator's map is awkward in hardware and list candidate range changes.
- Settle this before the ROM images and I/O-page devices fix the map.

**Non-Goals:**
- No schematics for fabrication, PCB or HDL.
- No simulator, ROM or opcode changes.
- No timing model of real chips beyond what the argument needs.

## Decisions

- **Deliverable is a doc plus deck section.** `docs/hardware.md` is the source; slides summarize it. Diagrams are Mermaid in the doc, matching `docs/memory-map.md`.
- **Period parts first.** Reason with a 65C02-class CPU, SRAM, flash/EPROM, 74HC decoders and latches, and a CPLD or small FPGA for the memory manager and video. Compare against an all-discrete build only where it changes a decision.
- **Treat `$D000`–`$D0FF` as one decoded page.** Check that the soft switches and devices fit 256 bytes and a single chip select.
- **Memory manager and video as bus masters.** Examine how the "runs at once, no added cycles" behavior maps to RDY halt or dual-port RAM, and how alpha blending is read out; note where the simulator is more generous than hardware.
- **Output is findings, not edits.** Each awkward range gets a recommendation and the backlog items it affects; the ADR records the decision.

## Risks / Trade-offs

- A real build may disagree with the simulator's zero-cycle manager; the doc states this rather than changing the simulator.
- Video bandwidth for blended 8bpp pages may force a layout change; that would reorder later backlog items.
- Deck and doc can drift; slide numbers and the ADR count on `glance` must stay true.
