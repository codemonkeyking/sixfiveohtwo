# Tasks

## 1. Machine

- [x] 1.1 In `internal/computer/bank.go`, set `IOBase` to `$0800`, size the I/O page to 512 bytes, `ROMBase` to `$D000`; route all device registers by low byte; add a shared `Protected` helper.
- [x] 1.2 Apply `Protected` in `FirstFirmware`, `FirstFirmwareChange`, memory manager fetch, and `filedev.go` read/write paths.
- [x] 1.3 Add a single `ProgramBase = $0A00` and use it in `internal/load`, `internal/osfs` and `internal/assemble`; check `cmd/go65` guards.

## 2. ROM and sources

- [x] 2.1 Reassemble `rom/monext.asm` at `$D000` and `rom/shell.asm` at `$D900`; update `rom/firmware.go` placement and size checks.
- [x] 2.2 Update I/O names in `include/kernal.asm`, `rom/*.asm`, `examples/**` (origin `$0A00`) and `examples/lib/mcc/crt.asm`.

## 3. Tests

- [x] 3.1 Update unit tests and `features/` for the new addresses; add cases for stores and loads at `$0800`, `$09FF`, `$0A00`, `$D000`, and refusals of files writing the I/O page.
- [x] 3.2 Grep for stale `$D0xx`, `$D100`, `$DA00` and `$0800` literals outside ADR history.

## 4. Docs and deck

- [x] 4.1 Write the new ADR (supersedes 0064's layout), mark 0064 superseded, add both to `docs/adr/README.md` and the AGENTS.md list.
- [x] 4.2 Update `docs/memory-map.md`, `docs/kernal.md`, and `docs/hardware.md` (confirm low bytes in the 512-byte page; fold "Today and revised" into the built map).
- [x] 4.3 Update deck slides `memmap`, `planes`, `mmregs`, `monitor`, `os`, `hwmap`, `hwbank`, `hwfind`, `glance`, `next`; keep `glance` counts true; republish the artifact with only changed files.
- [x] 4.4 Run `make test`, `make lint`, `make bdd`.
- [x] 4.5 Update the backlog note for items 8–13 now that the map is settled.
