# Design

## Context

Hires pages 1 and 2 are aux banks 2 and 3. `BANKSEL` picks the bank that BCLS, HPLOT, HLINE and FOVAL draw into, and `PAGE2` picks the bank on screen (page 1 while off). The memory manager (`$D080`–`$D08A`) runs main↔bank and in-bank commands at once, with no 6502 cycles, but cannot go bank to bank. `orbits.asm` BCLSes page 1 and redraws everything each frame, including up to 1,024 stored trail points from `$4000`–`$4BFF`, one HPLOT each.

## Goals / Non-Goals

**Goals:**
- A page copy that costs a few dozen 6502 cycles, whatever the page.
- Orbits: Sun and trail kept on page 2, copied to page 1 each frame, planets drawn on top.
- Constant frame cost, so a year stays about one minute for the whole run.

**Non-Goals:**
- Page flipping with `PAGE2` in orbits. Showing page 1 and copying onto it is simpler and keeps `GRAPH`'s default.
- Copying a rectangle or a stride. Whole pages only; other uses can call the memory manager command directly.

## Decisions

1. **One memory manager command, `MMCOPY` `$04`, with a destination bank register `MMDBANK` `$D08B`.** Bank to bank is the only missing move, and it fits the engine: it already does stash, fetch, fill and in-bank move.
   - **Rejected: copy through main RAM.** A page is 64,000 bytes and main has about 8 KB free in one place, so it takes eight or more round trips of two commands each.
   - **Rejected: a 6502 copy loop.** About 64,000 × 14 cycles, nearly a second per frame.
   - Same-bank `MMCOPY` behaves as `MMMOVE`, so the engine needs no special case.
2. **`BCOPY` at `$FFF0` copies the `BANKSEL` bank over the other hires bank.** Source bank = `BANKSEL & 3`; destination = `5 − source`. Anything but 2 or 3 stores no command, because the kernal first checks the bank, which also avoids copying the text bank by mistake. With `BANKSEL` 3 this is the "page 2 over page 1" copy; with 2 it saves page 1 to page 2.
   - It follows BCLS, HPLOT and HLINE, which all take their bank from `BANKSEL`, so a program already knows how to aim it.
   - **Slot:** `$FFF0` is the first free jump-table slot after PLOT `$FFED`; `$FFFA` onward is the vectors.
   - **ROM:** about 35 bytes. The kernal image freed 273 bytes in ADR 0067, so it fits.
3. **Orbits loop.**
   ```
   init:  GRAPH, SETPAL, BANKSEL=3, BCLS, Sun disk (page 2), VOYAGER start
   frame: BANKSEL=3, plot Voyager's new pixel (if on screen)
          BCOPY                       ; page 2 over page 1
          BANKSEL=2, FOVAL six planets (page 1)
          BRK
   ```
   - **Trail:** one HPLOT per frame on page 2, so the trail is a continuous line and no point list is kept. `VBASE`/`VEND`/`VNEXT`/`WALK`, `plotvoy`'s walk loop, and the `TRAILM` thresholds are removed.
   - **Off screen:** Voyager's pixel is plotted only while `VOFFS` is 0, as the trail was.
   - **Exit:** `done` still calls TEXT. `BANKSEL` is left at 2, the reset value.
4. **Retune once, then refit.** With the trail loop and BCLS gone, a frame is flat at an estimated 105–110k cycles, against the 124k first frame today. Earth's step is recomputed from the measured cost (step ≈ cycles ÷ 939 at 1.023 MHz), and every planet step again from its real period. `kgrav` depends on the step, so `TestOrbitsFit` is rerun and its table block replaced. The model's trail code is not needed: the model never tracked the trail.
5. **Trail test reads page 2.** The old test walked the point list in main memory. The new one reads bank 3 around three positions (launch, Jupiter encounter, Saturn encounter) taken from the model, and requires Voyager's palette index within 2 px.

## Risks / Trade-offs

- **[Depends on an unarchived change]** The orbits requirements and `orbits.asm` this edits come from `orbits-voyager-gravity`. → Archive that first; this plan is written against its delta text.
- **[Trail is now a per-frame pixel line]** At 1 px of Voyager motion per frame the line is solid; faster frames near Earth could leave gaps of 1–2 px. → Acceptable; the "no jump over 1 px" scenario already bounds it, and it is no worse than the 4-frame dots it replaces.
- **[Page 2 holds vi's text]** vi keeps its buffer in bank 3. Running orbits under the OS clears and draws over it. → Same as before: BCLS on page 1 and vi's window already share the aux area; vi reloads its file on start.
- **[ADR number]** 0068 is claimed on another open branch, so ADR 0069 is assumed; take the next free number when applying.
