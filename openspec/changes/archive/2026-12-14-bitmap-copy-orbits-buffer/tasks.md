# Tasks

## 1. Memory manager

- [x] 1.1 `internal/computer/bank.go`: register `MMDBANK` at `$D08B`, command `$04` copying `MMLEN` bytes between banks (same bank acts as move), refusal for a destination bank outside 1–3, and the I/O-page range through `$D08B`.
- [x] 1.2 Unit tests: registers read back, copy between banks, same-bank copy equals move, refused destination, no added cycles.

## 2. Kernal

- [x] 2.1 `rom/kernal.asm`: `bcopy` routine (BANKSEL bank to the other hires bank through the new command) and a `JMP` stub at `$FFF0`; confirm it fits and the image still assembles.
- [x] 2.2 `include/kernal.asm`: `KBCOPY`, `MMDBANK`, `MMCOPY`; note BCOPY in the SCRATCH clobber list if it uses `$00`–`$09`.
- [x] 2.3 Tests: BCOPY scenarios in `internal/computer` (3→2, 2→3, other memory and `BANKSEL` unchanged, under 100 cycles, text bank selection refused) and one BDD scenario.

## 3. Orbits

- [x] 3.1 `examples/orbits.asm`: Sun and Voyager's per-frame pixel on page 2, BCOPY, planets on page 1; remove BCLS-per-frame, the trail buffer and its walk loop; update the header comment.
- [x] 3.2 Measure the frame cost, retune Earth's step and every planet step, and rerun `ORBITS_FIT=1 go test -run TestOrbitsFit` to replace the generated table block.
- [x] 3.3 Orbits tests: trail read from bank 3, Sun on both pages, no planet on page 2, frame cost within 5% between frame 2 and year 3.5, cycle bounds retuned; keep the 6502-versus-model lockstep test.

## 4. Docs and records

- [x] 4.1 ADR 0069 (next free number) for the copy command and BCOPY, and its entry in `docs/adr/README.md` and the AGENTS.md list.
- [x] 4.2 `docs/kernal.md` (table, jump-stub list, memory manager section), `docs/memory-map.md`, README, and the deck slides `kernal`, `kcall`, `mmregs`, `glance` (entry-point and ADR counts) and `next`.

## 5. Integration

- [x] 5.1 Run `make test`, `go test ./...`, `make lint`, `make bdd`, and `openspec validate bitmap-copy-orbits-buffer`.
