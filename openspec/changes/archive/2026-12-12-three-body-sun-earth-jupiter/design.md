# Design

## Context

See proposal.md. UMUL/SMUL occupy `$FFB0`/`$FFB3`; TEXT starts at `$FFC0`, so three JMP stubs remain (`$FFB6`–`$FFBC`). SMUL’s body is `$FE80` (skip-JMP documented near `$FED0`). Aux bitmap is 320×200, HGR origin, HPLOT at `$FFC9`. Scratch `$00`–`$09` is already clobbered by multiply. HLINE owns `$14`–`$17`; BITX is `$12`/`$13`.

## Goals / Non-Goals

**Goals:**
- Restoring divide and sqrt in firmware so the demo does not ship long multiply-only Newton loops.
- Disks that stay visible after BCLS, clipped so a body near the edge does not wrap.
- One ADR for the jump-table split (math stubs vs FOVAL at `$FF00`).

**Non-Goals:**
- Real ephemerides, 3D, RK4, trails, or a fourth `$FFxx` stub.
- Changing HostLimit or the processor API.
- Exact solar-system scale for mass or radius (only ordering: Sun > Jupiter > Earth on screen).

## Decisions

1. **Jump table.** UDIV `$FFB6`, SDIV `$FFB9`, USQRT `$FFBC`. FOVAL JMP at `$FF00` (body packed after SMUL, before `$FFB0`). Alternative: steal TEXT `$FFC0` — rejected; TEXT/GRAPH stay a pair.

2. **UDIV / SDIV.** Restoring 32÷16 unsigned (shift-subtract). SDIV takes absolute values, calls UDIV, then restores sign (quotient negative iff signs differ). Zero divisor: carry set, no write. Alternative: only 16÷16 — rejected; `r²` is 32-bit after SMUL.

3. **USQRT.** Integer digit-by-digit or Newton on 16-bit `n` → 8-bit result in `$00`/`$01`. Gravity uses `r = sqrt(dx²+dy²)` then `1/r³` via UDIV.

4. **FOVAL.** Axis-aligned; for each clipped row `y`, half-width `rx * sqrt(ry² − dy²) / ry` using USQRT and UDIV, then store palette index A on aux (same mapping as HPLOT). Equal radii → disk. Radii: `$18`/`$19` (X), `$1A` (Y, 8-bit). Alternative: Bresenham outline only — rejected; fill is the visibility requirement.

5. **Orbits.** Three point masses, symplectic Euler, pairwise `a += GM Δ / r³` with a small `r²` floor so a close pass does not explode. Q8.8 (or Q4.12 if 8.8 overflows) in the example, not in the kernal. Map: Sun near (160,100); scale so Jupiter stays on-screen at 5 AU. Radii ~8 / 5 / 3. SETPAL yellow / cyan / orange. BRK per frame; KEYLAT → TEXT → RTS. ADR 0049 comments and `=` names.

6. **ADR 0054** records stubs, FOVAL `$FF00`, ZP `$18`–`$1A`, and that FOVAL may JSR UDIV/USQRT.

## Risks / Trade-offs

- [ROM overflow into `$FFB0`] → shrink FOVAL to HPLOT loops; keep math stubs first.
- [Instability / fly-off] → soften `r²`; smaller `dt`; pin a test that Earth is still on-screen after N frames.
- [FOVAL too slow vs HostLimit] → fill by row stores, not per-pixel JSR HPLOT; BRK still yields the host.

## Migration Plan

Kernal reload on next `computer.New`. Existing Mandelbrot/UMUL tests stay. Rollback: revert `rom/kernal.asm` stubs and drop `examples/orbits.asm`.
