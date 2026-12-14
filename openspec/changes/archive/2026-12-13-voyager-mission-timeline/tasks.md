# Tasks

## 1. Mission clock and timeline

- [x] 1.1 `examples/orbits.asm`: add a 24-bit mission clock `MT` that adds Earth's step each frame; define `TJ` = 383 and `TS` = 816 (years × 256), and comment the launch and encounter dates.
- [x] 1.2 Rewrite `voypos` around `T` = `MT` >> 8: launch→Jupiter and Jupiter→Saturn lerps with 16-bit `u` arithmetic through UMUL/UDIV, outbound radius `152 + (T − TS) × 7 / 32` capped at 255; remove `NJUP`, `NSAT`, `NSUB`, and the `FRHI` branch.

## 2. Planet rates and trail

- [x] 2.1 Give Jupiter and Saturn a fraction byte and steps `$0930` and `$03B3`; update the step comments.
- [x] 2.2 Record a trail point every 4 frames into `$4000`–`$4BFF` (`VEND` `$4C00`); keep redrawing the trail after BCLS.

## 3. Tests

- [x] 3.1 `internal/computer`: run orbits to `T` = 383 and 816 and check Voyager's pixel is within the planet's disk radius plus 1 px of Jupiter's and Saturn's centers; check outbound distance growth is 56 px per year ±10% from 3.187 to 3.5 years with no step over 1 px, including across frame 256; check the trail holds launch, Jupiter, and Saturn points. Keep the existing orbits tests passing.

## 4. Integration

- [x] 4.1 Run `make test`, `go test ./...`, `make lint`, `make bdd`, and `openspec validate voyager-mission-timeline`.
