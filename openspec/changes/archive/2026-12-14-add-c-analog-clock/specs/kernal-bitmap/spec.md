# Spec Delta

## ADDED Requirements

### Requirement: LINE draws a line on the hires bank
JSR `$FFF6` (LINE) MUST draw a straight line in the color index in A from (X0, Y0) to (X1, Y1) on the hires bank `BANKSEL` names, with X0 in `$12`/`$13`, Y0 in the Y register, X1 in `$14`/`$15`, and Y1 in `$16`. It MUST write both end pixels and, for any slope, exactly `max(|dx|, |dy|) + 1` pixels, one per step along the longer axis. A line with an end outside X 0-319 or Y 0-199 MUST draw nothing. LINE MUST NOT write the other hires bank or the text bank.

#### Scenario: Horizontal line
- **WHEN** a program calls LINE from (10, 5) to (19, 5) with color 7
- **THEN** exactly the ten pixels (10..19, 5) are 7

#### Scenario: Reverse direction draws the same pixels
- **WHEN** a program calls LINE from (199, 199) to (0, 0) after another from (0, 0) to (199, 199)
- **THEN** the same 200 pixels are set

#### Scenario: Out of range draws nothing
- **WHEN** a program calls LINE with X1 = 320
- **THEN** no pixel changes

### Requirement: C can call LINE
`include/go65.h` MUST declare `k_line(x0, y0, x1, y1, color)`, and `lib/go65/kernal.s` MUST provide `_k_line`.

#### Scenario: The clock draws with it
- **WHEN** `examples/bin/clock.c` is built
- **THEN** it draws its rim, ticks, and hands with `k_line` and carries no line routine of its own
