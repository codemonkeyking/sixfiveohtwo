# Tasks

## 1. Loader

- [x] 1.1 Write the image loader in free ROM: plain and extended images via the file device, main bytes by store, segments via the memory manager. Verify with a Go test that loads each form and checks memory and banks.
- [x] 1.2 Validate the whole header before any write (address, ROM, segment number, size, truncation); verify refused images leave memory and banks unchanged in tests.
- [x] 1.3 Pin the slot table to `OverlaySlot` and `crt.asm` with a test.

## 2. Host

- [x] 2.1 Stage the image the host builds (`.asm` with or without `.overlay`, `.c`) as the hidden read-only `/dev/image`, with `EIMAGE` from `Exec`/`Load` behind `FS.NativeLoad`. Verify with osfs tests that read `/dev/image` back.
- [x] 2.2 Route shell exec and `mon` loads through the loader (`sys_exec`, `sys_load`), with the monitor host setting `NativeLoad`. The Go loader stays as the reference behind `NativeLoad` off. Verify `make test` coverage stays at 90%.
- [x] 2.3 Verify with Godog that the existing overlay scenarios (`many.c -overlay`) and plain programs still pass, and add a scenario for a file that is not an image.

## 3. Docs and gates

- [x] 3.1 Write the next ADR (image format and 6502 loader); add it to `docs/adr/README.md` and the AGENTS.md record list.
- [x] 3.2 Update `docs/memory-map.md`, `docs/hardware.md`, the `os`, `syscalls`, `glance` and `next` slides, and republish the deck artifact.
- [x] 3.3 Run `make test`, `make lint` and `make bdd`.

## Workflow follow-up

- Archive the change and commit to `memory-map-and-backlog`.
