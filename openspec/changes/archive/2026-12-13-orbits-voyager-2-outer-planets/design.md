## Context

`orbits.asm` keeps each planet as a 16-bit phase (Jupiter and Saturn add a fraction byte) and maps it to pixels with a 16-bit angle, a 65-entry quarter sine, and a pixel radius. Voyager 1 is a fixed-point integrator (8.24 position, 1/2³² AU per frame velocity) with patched-conic turns at Jupiter and Saturn. Fitted constants (launch velocity, turns) come from `TestOrbitsFit` in a Go model that mirrors the 6502 arithmetic. A frame is about 124 000 cycles, tuned so one Earth year is about a minute.

## Goals / Non-Goals

**Goals:**
- Neptune's whole orbit on screen, with the inner planets gone.
- Voyager 2 hits the four real encounter dates within ±0.05 yr, then coasts out near 15 km/s.

**Non-Goals:**
- Voyager 2's real out-of-plane bends at Neptune; the view stays 2D, so the turns are fitted in-plane.
- Eccentricity, inclination, or Voyager 1 (dropped).

## Decisions

1. **Scale `17·√r`.** Neptune at 30.07 AU lands 93 px out, so its disk fits the 100 px half-height at any angle. Planet offsets become constants 17, 21, 39, 52, 74, 93; `VSCALE` becomes 17.
   - **Rejected: keep 31 and move the Sun.** Neptune would need 170 px, which cannot fit either axis.
2. **Epoch 1977-08-20.** Planet start phases are recomputed for that date from mean longitudes. The mission clock stays the unwrapped Earth phase, so Earth is at its launch longitude at clock 0.
3. **Slow-planet phase width.** At about 500 frames per year, Uranus moves 1.56 and Neptune 0.80 phase units per frame. An 8-bit fraction would put Neptune's period 0.5% off. Uranus and Neptune get a 16-bit fraction, and Jupiter and Saturn keep theirs.
4. **Flyby loop over four planets.** The closest-approach check becomes a loop over a planet table (orbit radius, speed, sphere of influence, turn cos/sin, previous distance). The gate is `|r − a|` under 112/256 AU, as before, so a frame far from every planet costs the same as now. Spheres of influence come from `a·(m/M)^0.4` (Uranus ≈ 0.35 AU, Neptune ≈ 0.58 AU), checked against the real flyby distances in the model.
5. **Fit order.** `TestOrbitsFit` solves the launch velocity for Jupiter at 1.89 yr, then the Jupiter turn so Saturn is hit near 4.02, then Saturn's turn for Uranus near 8.43, then Uranus's for Neptune near 12.01, then Neptune's so the post-Neptune in-plane speed is 3.2 AU/yr. Each turn stays within the 1–20 planet-radii deflection bounds. It prints the new constant block.
6. **Large-r force precision.** At 30 AU, `kgrav / R2` shrinks to a small integer and quantizes the pull. If the model shows an error above one pixel at Neptune, scale `kgrav` and the final shift by distance band. The model uses the same arithmetic, so it shows this at once.
7. **Retime.** Two fewer disks and two more flyby checks shift the frame cost; Earth's step and every planet step are recomputed to keep a year near one minute.
8. **No ADR.** No runtime, memory, or CPU API change; the capability spec carries the decisions.

## Outcome

- The fit hit every planet within 0.004 AU with one turn angle each; no extra freedom was needed. Encounters: Jupiter 1.88 yr, Saturn 4.05, Uranus 8.44, Neptune 11.98. Turns: 85.5°, 84.9°, 26.9°, −45.9°.
- Earth's step went from `$67` to `$72` (575 frames per year, about 107 000 cycles per frame).
- Sphere-of-influence constants were in the wrong units before (1/2^32 AU² against a distance² in 1/65536 AU²). They are now `(r·256)²`, so the sphere is real.
- Voyager's pixel scaling now rounds to nearest, so 16 AU lands within 1 px of 68 px at any angle.
- Uranus and Neptune use palette slots 9 and 10, so slots 6 and 7 (Mercury, Venus) stay unused.

## Risks / Trade-offs

- **[Fit may not converge for all four planets]** Real Voyager 2 used trajectory corrections and out-of-plane bends. → The turns are free fit parameters within the deflection bounds; if Uranus or Neptune cannot be hit, relax the encounter window to ±0.1 yr and say so in the spec.
- **[Frame counter]** The tour is about 6 500 frames, past 16-bit wrap risks only above 65 535. → The "no jump" scenario steps through every frame.
- **[Palette slots]** Two new colors must be free in the 16-entry palette. → Check on apply; Mercury's and Venus's slots are freed.
- **[Twelve minutes to Neptune]** At one year a minute the full tour takes about 12 minutes. → Acceptable; it matches the existing pacing.
