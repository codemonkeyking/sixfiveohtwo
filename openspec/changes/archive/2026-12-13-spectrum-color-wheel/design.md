# Design

## Context

See proposal.md. The example already walks palette slot 0 through a static RGBA table with SETPAL and BRK. Only the table changes.

## Goals / Non-Goals

**Goals:** violet to red in wavelength order; smooth enough steps to read as a gradient; still a static table.

**Non-Goals:** wavelength math in 6502; CIE colour-matching accuracy; a ping-pong sweep back from red to violet.

## Decisions

1. **Precomputed table.** 32 rows, one every 320/31 nm from 380 to 700 nm, from Dan Bruton's piecewise wavelength-to-RGB approximation with gamma 0.8 and an intensity falloff below 420 nm and above 620 nm. **Alternative:** CIE 1931 matching functions to sRGB: more accurate, but much of the spectrum is out of gamut and needs clipping, for little visible gain on a demo.
2. **32 rows.** Up from 24 for smoother steps; `HUEIDX*4` still fits one byte so the pointer code is unchanged.
3. **Wrap, not reverse.** After 700 nm the next frame is 380 nm. Both ends are dimmed by the falloff, so the jump from dark red to dark violet is soft.

## Risks / Trade-offs

- The approximation is perceptual, not physical. Acceptable for a palette demo.
