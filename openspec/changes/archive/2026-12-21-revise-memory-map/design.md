# Design

## Context

Today `internal/computer/bank.go` has `IOBase = $D000` and `ROMBase = $D100`; the mapper ignores stores at or above `ROMBase` and routes `$D0xx` to the soft switches, `BANKSEL`, memory manager, standard-I/O port and file device. Programs, the assembler default origin (`internal/load`, `internal/osfs`, `internal/assemble`) and `/bin` programs use `$0800`. `docs/hardware.md` already describes the revised map (ADR 0104).

## Goals / Non-Goals

**Goals:** I/O page at `$0800`–`$09FF`, programs from `$0A00`, ROM `$D000`–`$FFFF` (extension `$D000`–`$D8FF`, shell `$D900`–`$EFFF`), guards updated, docs and deck in step.

**Non-Goals:** new devices (backlog 8–12), prebuilt ROM images (13), changing register semantics, moving OS buffers `$0400`–`$07FF`, the aux banks or the kernal and monitor addresses.

## Decisions

- **Low bytes are kept.** `$D0xx` becomes `$08xx` (`$D070`→`$0870`, `$D0C0`→`$08C0`). Only the high byte changes, so register offsets stay in one table and `hardware.md`'s assumption holds. `$0900`–`$09FF` stays unassigned and reads `$00`.
- **One firmware predicate.** `FirstFirmware`, `FirstFirmwareChange`, the memory manager fetch and the file device read paths share a helper `Protected(addr)` = I/O page or `>= ROMBase`, so the two ranges are not duplicated (mirrors the "two ranges" DMA gate in `hardware.md`).
- **Constants drive everything.** Add `ProgramBase = $0A00` in one package and use it in `load`, `osfs` and `assemble` rather than literals; `include/kernal.asm` gets the new I/O names.
- **ROM images move by origin.** `rom/monext.asm` assembles at `$D000`, `rom/shell.asm` at `$D900`; the cold entry and jump table addresses in `memory-map.md`, `kernal.md` and tests follow. Free ROM shrinks by the `$D000`–`$D0FF` I/O page that is now ROM-backed, a net gain of 256 bytes.
- **New ADR supersedes 0064's layout** (I/O page, ROM start, loader guards); 0064 gets status "Superseded by ADR NNNN". `docs/hardware.md`'s "Today and revised" table is rewritten to a single map once built.

## Risks / Trade-offs

- Every example, `/bin` program, C runtime (`examples/lib/mcc/crt.asm`) and test hardcodes `$0800` or `$D0xx`; a missed literal fails late. Mitigate with a grep gate for stale addresses and `make test`, `make bdd`.
- Programs that previously used `$0800`–`$09FF` as RAM lose it; this is breaking by design.
- The monitor extension may overflow `$D000`–`$D8FF` at the new boundary; check the assembled size.
