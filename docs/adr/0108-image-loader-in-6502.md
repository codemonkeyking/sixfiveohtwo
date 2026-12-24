# 108. Images load through a 6502 loader and the file device

Date: 2026-12-21

## Status

Accepted. [ADR 0130](0130-segments-in-the-image-file.md) lets an image hold segments 6 to 31, which the loader leaves in the file.

Supersedes the host-side image load and overlay placement of [ADR 0065](0065-lightweight-os.md) and [ADR 0091](0091-mini-c-overlays.md) (the `PutBank` hook). Everything else in those records stands.

## Context

`osfs.loadImage` copied a load image into memory and `putSegments` wrote overlay segments to their aux banks, both inside the host's exec and load requests. The file device ([ADR 0099](0099-file-device.md)) and the memory manager ([ADR 0067](0067-aux-video-banks.md)) let 6502 code do the same work, and the file device is confined to the mounted root while the host's build cache lives outside it ([ADR 0078](0078-cache-compiled-c.md)).

## Decision

- **Image format.** A plain image is a load address and bytes. An extended image starts `$FF $FF` (no plain image can: that address is ROM), then load address, length and entry (2 bytes each), the main bytes, a segment count, and per segment its number (1 byte), length (2) and bytes.
- **Loader.** `ldimg` in the shell ROM at `$EA00`–`$EDF1` reads an image through the file device into a block buffer at `$0700`. Pass 0 reads the whole file and refuses it before any write (below `$0A00`, into ROM, segment above 3 or over 20 KB, truncated, shorter than three bytes). Pass 1 stores the main bytes and stashes each segment into its slot through the memory manager. A refused image changes nothing.
- **Host.** With `FS.NativeLoad`, `Exec` and `Load` return `EIMAGE` (201) with a path in `IOBUF`: a binary's own path in the root, or `/dev/image` for a source the host built. `/dev/image` is a hidden, read-only device serving the image the host last staged. The host builds `.asm` over two opposite fills to find the bytes the source wrote, keeps its firmware and OS-memory checks for sources, and writes an extended image when the source has `.overlay` sections. `sys_exec` and `sys_load` run `ldimg` when they see `EIMAGE`, and on failure close every handle and end the program the host began.
- **Reference path.** With `NativeLoad` off, `Exec` and `Load` still load in Go, as the host assembler stays the reference for `asm` ([ADR 0096](0096-native-assembler.md)). The Go loader is no longer on the machine's path and is covered by the existing `osfs` tests.

## Consequences

The machine holds no load or overlay-placement logic in Go. Loading costs 6502 cycles (about 45 per main byte, one pass of block reads more for the check) and the loader takes about 1 KB of free ROM, leaving `$E9C2`–`$E9FF` and `$EDF2`–`$EDFF` unused. Free ROM below the kernal is gone. The slot table lives in three places that a test keeps equal: `osfs.OverlaySlot`, the loader, and `examples/lib/mcc/crt.asm`.
