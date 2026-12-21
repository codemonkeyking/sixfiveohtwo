# Proposal

## Why

The memory map is about to be frozen by prebuilt ROM images and by new I/O-page devices (`/dev` entries, timer, sound, joystick, serial). Nobody has checked that the map, `BANKSEL` window and memory manager could be built from real chips. Working that out first may move byte ranges, and it is cheaper to move them before they are frozen.

## What Changes

- Add a hardware design doc, `docs/hardware.md`, with diagrams: address decoding for main RAM, ROM at `$D100`–`$FFFF` and the I/O page at `$D000`–`$D0FF`; the `BANKSEL`, RAMRD/RAMWRT and `$2000`–`$9FFF` window logic; the memory manager as a DMA-style engine; video RAM for banks 1–3 and the display read path.
- Add a chip list and a bill of rough parts (CPU, RAM, ROM, decoders, latches, bus buffers, video).
- Add a status deck section (new slides under `docs/deck/slides/`, `deck.json` order and sections) summarizing the design, and republish the deck artifact.
- Record any proposed change to ROM, RAM or bank ranges as a finding with its effect on later backlog items. Do not change the simulator in this change.
- Add an ADR for the outcome (hardware-feasible memory map, or the list of ranges to move), indexed in `docs/adr/README.md`.

## Capabilities

### New Capabilities

None. This change adds documentation only, so it sets `skip_specs: true`.

### Modified Capabilities

None. Any memory-map change the design suggests becomes its own proposal.

## Impact

- New: `docs/hardware.md`, diagrams (Mermaid in the doc), new slide files, an ADR.
- Edited: `docs/deck/deck.json`, the matching `glance` and `next` slides, `docs/adr/README.md`, `AGENTS.md` record list, `docs/memory-map.md` (link only).
- No Go, ROM or test changes. Informs backlog items for prebuilt ROM images and the I/O-page devices.
