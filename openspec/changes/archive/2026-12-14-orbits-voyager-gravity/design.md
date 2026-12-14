# Design

## Context

`orbits.asm` keeps each planet as a 16-bit phase (65536 per orbit; Jupiter and Saturn add a fraction byte) that advances a fixed step per frame. It maps that phase to pixels with `polar`, an 8-bit angle (256 per circle) into a 64-entry quarter sine table times a pixel radius. One frame is 109/65536 years (~601 frames per year), and the mission clock is the unwrapped Earth phase. Voyager comes from `voypos`, which interpolates angle and radius between Earth at launch, `JENC`, and `SENC` on the mission clock. The kernal offers UMUL 16×16→32, SMUL, UDIV 32÷16, SDIV, and USQRT of 16 bits. A frame costs ~102 000 cycles, and a test holds it to 90 000–115 000 cycles so one Earth year stays one minute at 1.023 MHz.

## Goals / Non-Goals

**Goals:**
- Saturn's whole orbit on screen, with room on the left for Voyager's escape.
- Voyager's path comes from gravity: a Sun-gravity cruise and real gravity-assist turns at Jupiter and Saturn.
- Encounters near the real dates, and the post-Saturn speed near the real 17 km/s.

**Non-Goals:**
- Integrating the planets: their circular orbits at real periods are kept, so they never drift. Eccentricity and inclination are not modeled.
- Voyager's climb out of the ecliptic after Titan; the view stays 2D.
- An n-body integrator for Voyager inside the spheres of influence. Patched conics replace it, because a 0.002 AU Jupiter pass cannot be resolved at one step per frame.

## Decisions

1. **Square-root display scale, Sun at (200, 100).** Planet pixel radii become constants `31·√a`: 19, 26, 31, 38, 71, 96. Voyager's heliocentric `(x, y)` in AU is drawn at `Sun + (x, y)·31/√r`. Saturn then spans x 104–296 and y 4–196, and the left 100 px are free for Voyager's escape toward ~180°.
   - **Rejected: shrinking the linear scale.** At 10 px per AU, the inner planets crowd inside 15 px.
2. **Voyager state in fixed point.**
   - **Position:** signed 32-bit `x`, `y` in 1/2²⁴ AU (8.24).
   - **Velocity:** signed 32-bit in 1/2³² AU per frame.
   - **Update (semi-implicit Euler, once per frame):** `v += a`, then `x += v >> 8`.
   - **Acceleration:** `a = −GM·r̂/r²`, with `GM = 4π² AU³/yr²` scaled to frames². From `(gx, gy)` in 1/256 AU: `R2 = gx² + gy²`, `r = ⌊√R2⌋` (a 32-bit bitwise square root in `orbits.asm`), `gg = min(kgrav / R2, $FFFF)` (a 32÷32 divide in `orbits.asm`), then per axis `(gg · ((|g| << 15) / r)) >> 11` through UMUL and UDIV.
   - **Freeze:** past 100 AU the physics stops, before 32-bit positions could overflow.
3. **Patched-conic flybys.**
   - **Trigger:** each frame, Voyager's distance to Jupiter and Saturn is checked against the sphere of influence (0.32 and 0.36 AU). At the first frame inside a sphere where that distance stops shrinking (closest approach), the relative velocity `u = v − v_planet` is rotated by a fixed `±δ`, with cos/sin constants. That keeps `|u|` and gives the real momentum exchange.
   - **Planet velocity:** `2π·a/P` along the tangent of its circle, from the same phase.
   - **Gate:** the distance is computed only while `|r − a|` is under 112/256 AU, which saves cycles away from the planets.
   - **Saturn's turn:** fitted, not taken from the real periapsis. Titan's pass threw Voyager 1 about 35° north, so in 2D only the in-ecliptic part of the turn shows. The real 184 300 km pass gives δ = 53°, and in 2D that leaves Voyager either bound (11.8 km/s) or far too fast. So δ_S is fitted, within the deflections for passes 1–20 Saturn radii out, to the in-plane outbound speed: 3.6 AU/yr, the ecliptic part of ~21 km/s at 35°. The fit gives δ_S = −16°.
   - **Jupiter's turn:** δ_J is fitted, as mission designers chose Jupiter's periapsis to aim at Saturn. The fit stays inside the angles for passes 1–20 Jupiter radii out, and gives 90° (the real pass was about 98°).
4. **Accurate planet positions.** The old 8-bit `polar` angle was up to 0.13 AU off at Jupiter, more than the 0.05 AU encounter tolerance. Planets now use a 16-bit angle into a 65-entry quarter sine (±32767) with linear interpolation, for physics (times the orbit radius in 1/2²⁴ AU) and for drawing (times the pixel radius, rounded to the nearest pixel). `polar`, `sine8` and the 8-bit `sintab` are gone.
5. **Fitted constants from a Go reference model.**
   - **Model:** a test-side Go model mirrors the 6502 fixed-point arithmetic bit for bit: phases, integrator, flyby, and display map.
   - **Fit:** `TestOrbitsFit` (skipped unless `ORBITS_FIT=1`) solves the launch velocity (Newton on two components) so Voyager is at Jupiter on a chosen frame. It then scans δ_J for a Saturn hit nearest the real dates, fits δ_S, and prints the generated table block at the end of `orbits.asm`. Result: Jupiter at 1.497 years, Saturn at 3.178 years (miss 0.005 AU), 3.60 AU/yr at 3.5 years.
   - **Normal tests:** they run the 6502 and check the scenarios against the model, so a drift between the two fails loudly.
6. **Frame retimed.** The physics and the finer planet math make a frame about 124 000 cycles instead of 102 000. To keep a year at about one minute, Earth's step goes from 109 to 132 (496.5 frames per year), and every planet step is recomputed from its real period. Saturn now uses 29.457 years, not 29.447.
7. **Mission clock stays.** It still times the trail, the encounter windows, and the planets. `voypos`'s interpolation segments, `JENC`/`SENC`, and the `TJ`/`TS` thresholds are removed.

## Risks / Trade-offs

- **[Frame cost]** Measured: the frame went from ~102k to ~124k cycles, so Earth's step was retuned (decision 6). The trail redraw still grows with its length, as before, so late frames run slower than one minute per year.
- **[Fixed-point precision]** A 32-bit square root from a 16-bit USQRT, and 1/r² in 32÷16 division, may lose bits near the Sun. → Voyager never goes below ~0.9 AU. The reference model catches any loss, because it uses the same arithmetic.
- **[Fit may not converge]** It converged without a trajectory-correction maneuver.
- **[Sqrt scale distorts speeds on screen]** Pixel speed is not proportional to real speed. → Speed scenarios are stated in AU/yr, not px.
