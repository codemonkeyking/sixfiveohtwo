# Design

## Context

`flyby` in `examples/orbits.asm` turns Voyager once per giant planet at closest approach and sets `DONE,PK` (`fbturn`). The mission clock `MTHI:MTLO` is whole years and 1/256 years since 1977-08-20. The date is drawn on page 2 by `date` when the month's last digit changes, with HCHAR and palette slot 12; BCOPY carries it to page 1. It is five characters at x = 272 and computes a two-digit year mod 100. The fitted flyby dates are 1979-07-09, 1981-08-26, 1986-01-24 and 1989-08-25.

## Goals / Non-Goals

**Goals:** a dated label for the launch and each encounter that clears after a year, a four-digit year, no change to the physics or the one-minute-year frame budget.

**Non-Goals:** labels for other events, new palette colors, changes to the fit.

## Decisions

**Detect, don't tabulate.** `fbturn` already is the encounter event, and the fitted dates come from the same code. A table keyed by mission date would repeat those dates and could disagree with the picture if the fit is retuned. The label's date is read from the same digits `date` computes each frame, so it always matches the date in the lower right at that moment, and the test compares the two.

**One event byte.** `ENCNEW` holds 0 for none, 1–4 for Jupiter to Neptune (`PK + 1`, set by `fbturn`), and 5 for Launch. The program sets it to 5 at start, so the launch label goes through the same path as an encounter.

**Label buffer.** A 16-byte buffer in program RAM (a labelled data block, not zero page) holds the text. When `ENCNEW` is not zero, after `date` has run this frame, the routine fills it: the name from an 8-byte table entry (name then NUL, `Jupiter`, `Saturn`, `Uranus`, `Neptune`, `Launch`), a space, the seven date characters `YYYY-MM`, then spaces to 15 characters and a NUL. It draws the buffer at (8, 188) on page 2 with HCHAR's opaque background (`HCHFLAG` bit 7, `HCHBACK` 0), so padding erases a longer old label. 15 characters is 120 px, so the label ends at x = 128; that corner is 114 px from the Sun and outside Neptune's orbit. It then clears `ENCNEW`.

**Clearing after a year.** When a label is drawn the routine stores the clear time `CLRHI:CLRLO = (MTHI + 1):MTLO` and sets nothing else; `CLRHI` of 0 means no label is up. Each frame, if `CLRHI` is not zero and `MTHI:MTLO` is at least that time, it fills the buffer with spaces, draws it, and sets `CLRHI` to 0. A new event overwrites the clear time. The compare is one 16-bit subtract per frame.

**New state in program RAM.** `ENCNEW`, `CLRLO`, `CLRHI`, and the year digits beyond the existing ones are labelled data bytes after the code, not zero page, because zero page is nearly full. Programs load at `$0800` in RAM, so those bytes are writable.

**Four-digit year.** Year is the 16-bit value `1977 + MTHI + carry` (the carry out of `MTLO + STARTP`). Digits come from subtracting 1000, 100, then 10 in a loop. The date has seven characters, so it starts at x = 256 (`1:0`) to keep the 8 px right margin. The redraw trigger stays the month's last digit, because a year change always comes with December to January.

**Color.** Both reuse palette slot 12.

## Risks / Trade-offs

- The label shows at closest approach, not on entering the sphere of influence, so it appears a few frames after Voyager reaches the disk.
- Two events in one frame would lose the first; the fitted dates are years apart.
- The extra per-frame compare and the per-event draw (up to 15 glyphs) are small, but `TestOrbitsFrameFitsOneMinuteYear` must still pass.
