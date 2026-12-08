# Design

## Context

See proposal.md Why. Cursor lives at `$24`/`$25`. Jump table uses `$FFD2`, `$FDED`, `$FFE7`, `$FFEA`. Next three bytes in `$F800`–`$FFEF` are `$FFED`–`$FFEF`. `hello.asm` homes the cursor after 24 SCROLLs then prints at 0,0.

## Goals / Non-Goals

**Goals:**

- One JMP that programs can JSR instead of STA `$24`/`$25`.
- Center “Hello, World!” (13 glyphs) at column 33, row 11.

**Non-Goals:**

- Read-cursor (C64 PLOT with carry set).
- Clamping; out of range is a no-op on `$24`/`$25`.
- Changing CHROUT wrap or SCROLL.

## Decisions

- **`$FFED` JMP plot.** Fits the existing kernal window. Alternative: C64 `$FFF0` — rejected; that sits past `$FFEF` and before hardware vectors.
- **X = column, Y = row.** Matches C64 PLOT set. Alternative: A = row — rejected; both axes need a register and A is the CHROUT glyph.
- **Y ≥ 24 or X ≥ 80: RTS without store.** Row 24 is CHROUT’s “scroll then write” sentinel; PLOT must not put the cursor there by accident.
- **hello.asm:** after the scroll loop, `LDX #33` `LDY #11` `JSR $FFED`, keep `$26=$20`, then existing CHROUT loop. Drop the home STA `$24`/`$25`.

## Risks / Trade-offs

- [PLOT clobbers A] → Save A if hello needs it; the greeting loop reloads A from the string.
- [13-char string, odd remainder] → Column 33 leaves 34 blank cells on the right; visually centered enough.

## Migration Plan

Ship PLOT and hello together. Rollback is previous `rom/kernal.asm` and `examples/hello.asm`.
