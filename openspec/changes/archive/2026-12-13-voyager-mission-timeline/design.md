# Design

## Context

`orbits.asm` advances each planet's 16-bit phase (65536 per orbit) by a fixed step per frame. Earth's step (`STEPL`/`STEPH` = 109) defines the year: 65536 / 109 ≈ 601 frames per year at ~102 000 cycles per frame. `voypos` picks a segment from the frame count (`FRLO`/`FRHI`): Earth→Jupiter lerp for frames 0–100 (`NJUP`), Jupiter→Saturn for 101–215 (`NSAT`, `NSUB`), then radius `SATOFF + (frame − 216)` px, or 255 once `FRHI` is non-zero. Angles come from `lerpang` between Earth's launch phase, `JENC` `$5A73`, and `SENC` `$8044`. Those encounter angles already match Jupiter's and Saturn's real longitudes at 1.495 and 3.187 years (within 0.2°); only the timing and rates broke. The trail stores 3 bytes per frame in `$4000`–`$42FF` (256 points).

## Goals / Non-Goals

**Goals:**
- Voyager's encounters and outbound speed match the real mission in Earth years, whatever the frames-per-year rate.
- Jupiter and Saturn sit under Voyager at the encounters.

**Non-Goals:**
- Real trajectory curvature (gravity assists stay linear interpolation) or Voyager's climb out of the ecliptic after Titan.
- Fractional steps for Mercury, Venus and Mars (their rounding error is under 0.4%).

## Decisions

1. **Mission clock = unwrapped Earth phase.** Add a 24-bit counter `MT` that adds Earth's step every frame. Its top 16 bits are years × 256 (`T`). Jupiter's encounter is `TJ` = 383 (1.495 × 256), and Saturn's is `TS` = 816 (3.187 × 256). Retuning frame speed later then only changes Earth's step. Counting frames and rescaling `NJUP`/`NSAT` was rejected, because it would break again at the next timing change, and the counts no longer fit in a byte.
2. **Segments in `T`:**
   - Launch→Jupiter: `u = T × 255 / TJ`; the angle lerps Earth's launch phase→`JENC` and the radius lerps 16→80 px.
   - Jupiter→Saturn: `u = (T − TJ) × 255 / (TS − TJ)`; the angle lerps `JENC`→`SENC` and the radius 80→152 px.
   - Outbound: radius `152 + (T − TS) × 7 / 32` (56 px per year), capped at 255.
   - The 16-bit `T` and the kernal's UMUL/UDIV replace the 8-bit `FRLO` arithmetic.
3. **Fractional Jupiter and Saturn phases.** Each gets a fraction byte below its 16-bit phase. The steps become Jupiter `$0930` (9.1875) and Saturn `$03B3` (3.699) in 1/256 units, for periods of 11.87 and 29.46 years.
4. **Trail every 4 frames.** One point every 4 frames, in a 1024-point buffer at `$4000`–`$4BFF`. That covers 4096 frames, about 6.8 years. `VEND` moves to `$4C00`.

## Risks / Trade-offs

- **[Slow tests]** Reaching Saturn takes ~1916 frames, about 200M cycles. → Run the encounter tests once each, sharing a single run that checks Jupiter on the way to Saturn. If that is too slow, a test may seed `MT` and the planet phases to their 1.495-year values and run one frame.
- **[Off screen soon after Saturn]** At 180° and 152 px, Voyager leaves the 320-px-wide bitmap about 0.14 years after Saturn. This is correct at 16 px per AU; HPLOT clips.
- **[Trail spacing]** The same 256-direction angle makes Voyager's trail step about 4 px at a time near Saturn, so "near" in the trail scenario means within one angle step (4 px). The encounters still match exactly, because Voyager and the planet use the same angle byte.
- **[Encounter accuracy]** The 8-bit angle sent to `polar` gives about 1.4° steps, or up to about 4 px at Saturn's radius. → The scenarios allow the disk radius plus 1 px. If that fails, `polar` gets the angle's fraction byte, or the radius is set to the planet's exact pixel at the encounter.
