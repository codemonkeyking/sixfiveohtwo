# Proposal

## Why

Voyager 2 leaves Neptune heading straight up the screen and goes off the top at about year 13, because the Sun sits at (200, 100) and the top edge is only 100 px away. The escape is the longest part of the story and the screen cuts it short.

## What Changes

- Turn the whole view 90 degrees clockwise: the planets, Voyager, and its trail. What was up is now right. This is a change of the mapping to pixels only; the physics, the fitted launch velocity and flyby turns, and the dates stay as they are.
- Move the Sun from (200, 100) to (100, 100). Neptune's orbit (93 px) still fits on screen, and Voyager's path after Neptune now runs about 220 px to the right instead of 100 px up.
- Update the spec text and tests that name the Sun's pixel.

Out of scope: changing the square-root scale, the flyby fit, or where the title, label, and date sit.

## Capabilities

### New Capabilities
<!-- None. -->

### Modified Capabilities
- `three-body-orbits`: the Sun's position and the direction of the view, and a requirement that Voyager's escape runs right.

## Impact

- `examples/orbits.asm` (`CXLO`, `ppix`, `vdisp`), `internal/computer/orbits_model_test.go` (the Go model's pixel mapping), and the tests that look at pixel (200, 100).
- No kernal, ADR, or memory-map change.
