# Design

## Context

Scan of `rom/*.asm` (6,458 lines): exact repeated instruction sequences are rare (a few `ASL`/`ROL` shift runs). The savings are in duplicated routines and call idioms. Constraints: the monitor and extension must run with no shell (ADR 0082); the kernal and monitor sit in the `$F000` area, the extension at `$D000`, the shell at `$D900`; output goes through different entries (`COUT` in the monitor, `mout` in the extension, `out` in the shell), which is why each image carries its own hex printer.

## Goals / Non-Goals

**Goals:** a ranked, measured list of merges; each merge keeps behavior and entry addresses; report bytes freed per window.

**Non-Goals:** new features; moving the memory map; unrolled kernal shifts (`ASL`/`ROL` runs trade bytes for cycles and stay); rewriting algorithms.

## Decisions

- **Measure first.** Task 1 assembles each image before and after and prints the free ranges; a merge is kept only if it frees bytes in the window it sits in.
- **Where shared code lives.** Hex digit output and parsing go to the monitor image (`$F000`, free block `$F6A8`–`$F7EF`), since the monitor is always present. The shell and extension call it by a fixed address, listed in `docs/memory-map.md` next to `YIELD`. Alternative: the kernal jump table, rejected because the table is a published ABI for programs.
- **Output through a vector.** The shared hex printer returns the digit in A through a caller-supplied output call: the caller loads A with the byte and the printer calls `JSR` to a per-image print routine at a zero-page vector. Alternative: one `COUT` wrapper that saves X and Y for everyone. It costs a few cycles per call, so it is used only for the shell and extension if a vector costs more bytes than it saves.
- **Inline strings.** `JSR putsi` followed by the NUL-terminated text prints it and returns after the NUL by adjusting the return address. About 20 bytes for the routine, 4 bytes saved at each of 22 sites, so about 70 net; kept only if the per-image net is positive.
- **Order.** Hex output and parsing first (about 110 bytes), inline strings next (about 70), `skipsp`/`crout` and the kernal `MMCMD` sites last (about 40, measured).

## Risks / Trade-offs

- Cross-image calls add a coupling between ROM windows → pin each address in a test and in the map doc.
- Inline strings break if a caller jumps over the string → use only at straight-line print sites, with a test that runs each message once.
- The monitor window `$F000`–`$F7EF` has 328 free bytes; the shared code must fit there with room left → budget 80 bytes.

## Open Questions

- Whether the shell's `out` (saves X/Y) and the extension's `mout` (swaps zero page) can share a printer: decide from the measurement in task 1.
