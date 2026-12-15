# Design

## Context

Planets are placed by `ppix` as `Sun + r·(cos, sin)` and Voyager by `vdisp` as `Sun + scaled (GX, GY)`, with y down on screen. Voyager's escape is almost straight up (offset (+18, −96) at year 13), so the top edge ends the trail. The label and title occupy the left and top edges, the date the lower right.

## Goals / Non-Goals

**Goals:** more of Voyager's post-Neptune path on screen; Neptune's orbit still whole; no change to the physics or its fit.

**Non-Goals:** a new scale, moving other text.

## Decisions

**Rotate at the mapping.** A clockwise quarter turn on a y-down screen sends an offset (dx, dy) to (−dy, dx), so up (0, −1) becomes right (1, 0). `ppix` and `vdisp` already compute the x and y offsets separately: x now comes from the old y offset, subtracted from the Sun's x, and y from the old x offset, added to the Sun's y. The 6502 state (positions, velocities, phases) is untouched, so `TestOrbitsFit` and the flyby dates do not change. Rotating the initial longitudes instead would change nothing visible and would invalidate the fit.

**Sun at (100, 100).** Neptune's orbit needs 93 px each way, so x = 100 leaves 7 px on the left and the same on the right of the orbit, and y = 100 keeps 7 px top and bottom. Larger x would cut the orbit; smaller is not possible. At the lower left the label (x 8–128, y 188–196) can touch the lowest point of Neptune's orbit at (100, 193), but Neptune is in the upper right until well after 1990. Voyager's path then has 220 px to the right of the Sun.

**Go model.** `orbitsModel.planetPx` and the Voyager pixel in `orbits_model_test.go` change the same way, so the frame-by-frame comparison with the 6502 still holds.

## Risks / Trade-offs

- A planet's disk can cover the title or the label text at a few angles; planets draw on page 1 over page 2, so the text is hidden, not corrupted.
- Tests that check pixel (200, 100) move to (100, 100).
