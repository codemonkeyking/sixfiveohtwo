# Proposal

## Why

The host still loads images and places overlay segments (`osfs.loadImage`, `putSegments`, `OverlaySlot`, the `PutBank` hook). The file device and memory manager now let 6502 code do both, so the host should hold no load logic (backlog row 7, PR 6 of `inventory-go-host-services`).

## What Changes

- Add an extended load image that carries overlay segments after the main bytes. A plain image (address, bytes) is unchanged.
- A 6502 loader in ROM reads an image through the file device, stores main bytes in program memory, and stashes each overlay segment into its slot through the memory manager.
- The shell's exec and `mon` load use the 6502 loader. The host `loadImage`, `putSegments` and `PutBank` leave the load path.
- The host assembler writes the extended image when a source has `.overlay` sections, so exec of such a source builds it on the host and loads it through the same loader. Native `asm` still refuses `.overlay`.
- ADR for the image format and loader; update `docs/memory-map.md`, `docs/hardware.md`, and the `os`, `syscalls`, `glance`, `next` slides.

## Capabilities

### New Capabilities
- `overlay-images`: the extended load image format and the 6502 loader that places main bytes and overlay segments.

### Modified Capabilities

## Impact

`rom/shell.asm` (or a free ROM window), `internal/osfs`, `internal/monitor/osreq.go`, `internal/assemble`, `docs/adr`, `docs/memory-map.md`, `docs/hardware.md`, `docs/deck/`. Takes ROM space; SYSLOAD's request code may go away.
