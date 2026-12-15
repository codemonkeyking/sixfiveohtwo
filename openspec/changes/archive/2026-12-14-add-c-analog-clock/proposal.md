# Proposal

## Why

The C examples (`snake`, `cplot`) never use the hires text font or the real-time clock. An analog clock shows C reading the host time and drawing lines and text on the 320x200 bitmap, and it is the first C program that needs `HCHAR` and the RTC registers.

## What Changes

- New `examples/bin/clock.c`, run as `clock` from the OS shell. It draws a clock face with a rim, 12 hour ticks, and hour, minute, and second hands on hires page 1, and redraws once a second until a key is pressed.
- A digital line `YYYY-MM-DD HH:MM:SS` at the top of the page, drawn with the hires font.
- `include/go65.h` gains `k_hchar` and the `HCH*` and `RTC*` names; `lib/go65/kernal.s` gains the `_k_hchar` wrapper. Nothing else is missing from the kernal.
- New kernal routine LINE at `$FFF6` ([ADR 0076](../../../docs/adr/0076-kernal-line.md)) and `k_line` in C, so `clock.c` carries no line code of its own.
- Docs: `docs/c.md`, README examples, deck `examples` and `next` slides.

## Capabilities

### New Capabilities
- `analog-clock`: the clock example's face, hands, digital line, and exit.

### Modified Capabilities
- `kernal-bitmap`: LINE draws a hires line.
- `c-runtime`: C programs can call `k_hchar` and read the RTC registers through `go65.h`.

## Impact

- New `examples/bin/clock.c`, new `features/clock.feature`.
- `include/go65.h`, `lib/go65/kernal.s`, an `internal/cc` link test for the clock and `k_hchar`.
- `docs/c.md`, `README.md`, `docs/deck/slides/examples.html` and `next.html`.
- No Go runtime or kernal ROM changes.
