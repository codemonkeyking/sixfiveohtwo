# Proposal

## Why

`examples/wheel.asm` steps RGB channels between 0 and 255 around the full hue circle (red, yellow, green, cyan, blue, magenta, back to red, then a fade through black). It reads as a generic RGB sweep. John wants it to look like light: violet through to red, the order of wavelengths in the visible spectrum.

## What Changes

- Replace the 24-row RGB ramp in `examples/wheel.asm` with a 32-row table sampled from 380 nm to 700 nm, then wrap to violet.
- Name the spectrum in the README table, `docs/kernal.md`, and `make help`.
- Add a load test that the assembled table starts violet, never rises in hue, and ends red.

## Capabilities

### Modified Capabilities

- `text-display`: the color-wheel table follows the visible spectrum.
- `project-readme`: the README describes the wheel as violet to red.

## Impact

`examples/wheel.asm`, `internal/load/load_test.go`, README, `docs/kernal.md`, Makefile help text. No kernal, CPU, or host change.
