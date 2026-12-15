# Tasks

## 1. Resolve open placement questions

- [x] 1.1 Assemble the ROM images in a Go test and record the free bytes in the kernal region and the jump-table slot for HCHAR; pick free zero-page bytes for foreground, background, and flags (`$FFF3`, body at `$EF00`, `$1B`–`$1D`)
- [x] 1.2 Write ADR 0073 (8×8 size, bank 1 `$F800` placement, glyph source) and add it to `docs/adr/README.md` and the AGENTS.md record list

## 2. Font data

- [x] 2.1 Add the 96-glyph 8×8 table as Go data and write it into bank 1 `$F800` in `computer.New`
- [x] 2.2 Test the table: space and `$7F` blank, `A` not blank, no other bank 1 byte above `$16FF` written

## 3. HCHAR

- [x] 3.1 Implement HCHAR in `rom/kernal.asm` with fetch, clip, opaque and transparent background, and stash
- [x] 3.2 Add the entry to `include/kernal.asm` and `docs/kernal.md`
- [x] 3.3 Test the three scenarios (origin, opaque background, right-edge clip) plus an out-of-range character and a Y clip, in `internal/computer`
- [x] 3.4 Add a Godog scenario in `features/` that writes a word on the hires page

## 4. Docs and checks

- [x] 4.1 Update `docs/memory-map.md`, `docs/deck/slides/{memmap,kernal,glance,next}.html` and `docs/backlog.md` (remove item 1)
- [x] 4.2 Run `make test`, `make lint`, and `make bdd`
