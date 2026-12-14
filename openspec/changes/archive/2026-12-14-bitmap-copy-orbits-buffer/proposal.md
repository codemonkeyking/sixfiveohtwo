# Proposal

## Why

`orbits.asm` redraws everything every frame: BCLS, the Sun, six planets, and Voyager's whole trail (one HPLOT per stored point, up to 1,024 of them). The trail loop makes late frames about twice as slow as early ones, so one Earth year drifts from a minute, and the trail needs its own 3 KB point list in main RAM. The two hires pages are already a back and a front buffer, but nothing can copy one onto the other: the memory manager moves bytes only inside one bank, and a 64,000-byte page cannot pass through main RAM.

## What Changes

- **Memory manager copy.** A new command `MMCOPY` (`$04`) copies `MMLEN` bytes from bank `MMBANK` at `MMOFF` to a second bank, named by a new register `MMDBANK` (`$D08B`), at `MMDST`. The host does it at once with no added cycles, like the other commands.
- **Kernal `BCOPY`.** A new entry at `$FFF0` copies all of the hires bank `BANKSEL` names (2 or 3) over the other hires bank. With `BANKSEL` = 3 that is hires page 2 over hires page 1.
- **Orbits draws behind the scenes.** `orbits.asm` draws the Sun once, and each frame Voyager's new trail pixel, on hires page 2. It then BCOPYs page 2 over page 1 and FOVALs the six planets onto page 1. The per-frame BCLS, Sun redraw and trail loop are gone, and so is the 3 KB trail buffer.
- **Frame cost stays flat.** With no trail loop, frames cost the same at year 0 and year 3.5, so Earth's step is retuned once to keep a year at about one minute. The fit is rerun because the step sets the gravity step.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `memory-manager`: register `MMDBANK`, command `MMCOPY`, and the refusal rule for it.
- `kernal-bitmap`: BCOPY.
- `aux-banks`: the include file names the new register, command and entry.
- `three-body-orbits`: double-buffered drawing, and a trail that lives on page 2 instead of a point list.

## Impact

- `internal/computer`: memory manager register, command and I/O-page range; tests.
- `rom/kernal.asm`, `include/kernal.asm`: the BCOPY routine, jump stub `$FFF0`, and names.
- `examples/orbits.asm`: new frame loop, trail buffer removed, step retuned and refit; `internal/computer` orbits tests.
- Docs: `docs/kernal.md`, `docs/memory-map.md`, README, ADR 0069 (next free number when applied), the status deck slides `kernal`, `kcall`, `mmregs`, `glance` and `next`.
- **Builds on `orbits-voyager-gravity`**, which is applied but not archived. Archive it first: this change modifies the requirements it adds.
