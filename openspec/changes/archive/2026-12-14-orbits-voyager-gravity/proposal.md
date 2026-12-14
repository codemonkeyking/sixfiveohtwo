# Proposal

## Why

`examples/orbits.asm` draws distances at 16 px per AU, so Saturn's 152 px orbit is 304 px tall on a 200 px bitmap: the top and bottom of its orbit are always off screen. The motion is also not physics. Each planet turns a fixed angle per frame on a circle, which gives correct periods but no gravity. Voyager 1 slides along straight blends of angle and distance between fixed encounter points, with no slingshot at Jupiter or Saturn. The `three-body-orbits` spec still claims Newtonian `GM/r²` motion, which the code has not done since the planets were added.

## What Changes

- **Square-root distance scale.** A body at `r` AU is drawn at `31·√r` px from the Sun, so Saturn's whole orbit fits: Mercury 19, Venus 26, Earth 31, Mars 38, Jupiter 71, Saturn 96 px.
- **Sun at x = 200.** The Sun moves right of center, leaving about 100 px on the left for Voyager's escape after Saturn. Saturn's orbit spans x 104–296 and y 4–196.
- **Voyager flies by gravity.** Voyager keeps a heliocentric position and velocity in fixed point, and each frame integrates the Sun's gravity. At Jupiter and Saturn, a patched-conic gravity assist turns its planet-relative velocity by the real hyperbolic deflection angle. A Go fitting test picks the launch velocity and the two flyby turn directions, so the integrated path reaches Jupiter and Saturn near the real dates.
- **Planets stay on circles at their real periods.** They are not integrated, so they keep their 1977 longitudes and never drift.
- **The spec says what the code does.** The stale Newtonian requirement is rewritten. The Voyager timeline requirements change from exact scheduled dates to physics with tolerances.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `three-body-orbits`: the layout and scale, the planet motion, and Voyager's timeline and outbound requirements.

## Impact

- `examples/orbits.asm`: layout constants, Voyager state and integrator, flyby step, and the sqrt display mapping.
- `internal/computer`: orbits tests (encounters with tolerances, outbound speed in AU/yr, on-screen checks, frame cycle budget), plus a Go reference model of the fixed-point integrator used by the fitting test.
- No kernal, monitor or OS changes.
