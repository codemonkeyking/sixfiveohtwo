# Spec Delta

## ADDED Requirements

### Requirement: C can draw hires text and read the clock
`include/go65.h` MUST declare `k_hchar(unsigned x, unsigned char y, char c)` for the kernal `HCHAR` routine, and MUST name `HCHINK`, `HCHBACK`, `HCHFLAG`, `RTCSNAP`, and the seven RTC field registers. `lib/go65/kernal.s` MUST provide `_k_hchar`.

#### Scenario: A C program draws a glyph
- **GIVEN** a C program that calls `k_hchar(8, 8, 'A')` with `HCHINK` set
- **WHEN** it is built for go65 and run on the BANKSEL hires bank
- **THEN** pixels in the 8x8 cell at (8, 8) hold `HCHINK` where the glyph has ink

#### Scenario: A C program reads the time
- **WHEN** a C program writes any value to `RTCSNAP` and reads `RTCHOUR`
- **THEN** it gets the hour of that snapshot, 0 to 23
