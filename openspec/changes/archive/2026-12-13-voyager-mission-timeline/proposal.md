# Proposal

## Why

Voyager 1 in `examples/orbits.asm` runs on frame counts tuned for the old ~68 frames per year: Jupiter at frame 101 and Saturn at frame 216. ADR 0067 made a frame about 9× cheaper, and the steps were rescaled to ~601 frames per year. Now Voyager reaches "Jupiter" after 0.17 years and "Saturn" after 0.36 years, far ahead of the planets. After Saturn it moves outward 1 px per frame (about 37 AU per year), and at frame 256 its radius jumps to 255 because the timeline reads only the low byte of the frame count. Jupiter and Saturn also drift from their real periods, because their per-frame steps rounded to whole units (9 for 9.19, 4 for 3.70).

The real mission: launch 1977-09-05, Jupiter encounter 1979-03-05 (1.495 years), Saturn encounter 1980-11-12 (3.187 years), then outbound at about 3.5 AU per year.

## What Changes

- Voyager's timeline runs on a mission clock in years, kept as the unwrapped sum of Earth's phase steps, so it no longer depends on frames per year. Jupiter is reached at 1.495 years and Saturn at 3.187 years.
- After Saturn, Voyager moves outward at about 3.5 AU per year (56 px per year), smoothly, with no jump when the frame count passes 255.
- Jupiter and Saturn advance with 8 fractional bits per step, so their periods match 11.86 and 29.46 Earth years to within 0.5%, and each is under Voyager at its encounter.
- The trail records one point every 4 frames in a larger buffer, so it covers launch through Saturn and beyond.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `three-body-orbits`: adds a requirement for Voyager's mission timeline, encounters, outbound speed, and trail.

## Impact

- `examples/orbits.asm` only (timeline, Jupiter/Saturn phases, trail buffer `$4000`–`$4BFF`).
- `internal/computer` orbits tests: new encounter and outbound tests.
- `docs/kernal.md` and the README describe orbits; their wording stays accurate.
