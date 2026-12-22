# Tasks

## 1. Loader

- [ ] 1.1 Write the image loader in free ROM: plain and extended images via the file device, main bytes by store, segments via the memory manager. Verify with a Go test that loads each form and checks memory and banks.
- [ ] 1.2 Validate the whole header before any write (address, ROM, segment number, size, truncation); verify refused images leave memory and banks unchanged in tests.
- [ ] 1.3 Pin the slot table to `OverlaySlot` and `crt.asm` with a test.

## 2. Host

- [ ] 2.1 Make the host assembler write the extended image for sources with `.overlay`, cached like compiled C. Verify with a round-trip test against `AssembleOverlays`.
- [ ] 2.2 Route shell exec and `mon` loads through the loader; remove `loadImage`, `putSegments`, `PutBank` and `ReqLoad` where unused. Verify `make test` coverage stays at 90%.
- [ ] 2.3 Add a Godog scenario that runs an overlay program (`many.c -overlay`) and a plain program from the shell.

## 3. Docs and gates

- [ ] 3.1 Write the next ADR (image format and 6502 loader); add it to `docs/adr/README.md` and the AGENTS.md record list.
- [ ] 3.2 Update `docs/memory-map.md`, `docs/hardware.md`, the `os`, `syscalls`, `glance` and `next` slides, and republish the deck artifact.
- [ ] 3.3 Remove the row from the inventory plan if tracked there, then run `make test`, `make lint` and `make bdd`.

## Workflow follow-up

- Archive the change and commit to `memory-map-and-backlog`.
