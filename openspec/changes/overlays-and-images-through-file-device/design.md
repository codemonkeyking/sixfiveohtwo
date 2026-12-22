# Design

## Context

Observed: `osfs.loadImage` (`osfs.go:668`) checks firmware and OS memory, then copies bytes; `putSegments` writes segments through `PutBank` (ADR 0091, `OverlaySlot`). Both run inside the host's exec/load service (`osreq.go`, requests 21 and 24). The file device (`$0800` page, ADR 0099) reads a file into main memory, 256 bytes a command; the memory manager (ADR 0067) stashes main to a bank without cycles. `/bin` images are built by `asm`; only the host assembler emits segments.

## Goals / Non-Goals

**Goals:** a loader in 6502 for plain and extended images; byte-identical memory and banks to today.

**Non-Goals:** native `.overlay` in `asm`; changing slot layout; the exec lookup (PR 2) or build chain.

## Decisions

- **Image format.** Magic `$FF $FF` marks an extended image; `$FFFF` is firmware, so no plain image starts with it. Records follow the spec, with lengths so the loader never scans. Alternative (sibling `.ovl` files) rejected: two files can drift.
- **Loader in ROM.** A routine in free ROM (placed with `TestFirmwareImagesDoNotOverlap` in mind). It reads each block into a 256-byte buffer, copies main bytes to their address by store, stashes segments with the memory manager. Alternative: new file-device commands. Rejected: the device stays a pure file port.
- **Protection moves into the loader.** The check against `< $0A00` and ROM is done in 6502 before the first write, over header lengths, so a refused image changes nothing. Firmware writes by a stray store are dropped by hardware anyway.
- **Overlay sources.** Exec of an overlay `.asm` stays a host build (`EBUILD` is not used); the host writes the extended image to the cache and the shell loads it. Request 24 (`ReqLoad`) and the Go `loadImage`/`putSegments`/`PutBank` are removed once nothing calls them; `-headless` and Go tests load through the same 6502 routine.
- **Slots.** `OverlaySlot` becomes a table in the loader, shared with `examples/lib/mcc/crt.asm`; a test pins the two together.

## Risks / Trade-offs

- ROM space is tight → place the loader in free ROM after the shell and update the map docs.
- Loading costs 6502 cycles, about 10 per byte → acceptable; overlay stashes use the memory manager.
- Tests that call `Exec` directly lose the Go load path → give them a helper that runs the loader.
