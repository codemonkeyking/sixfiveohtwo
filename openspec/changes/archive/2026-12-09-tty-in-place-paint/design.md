# Design

## Context

See proposal.md. `display.Device.Flush` calls `ClearTerminal` (`CSI 2J` then `CSI H`) then `FormatTextPage`. `go65` flushes at each BRK/stop. `hello.asm` BRKs after every SCROLL/RSCROLL; `lorem.asm` has no BRK. Stdlib only; no new module.

## Goals / Non-Goals

**Goals:**

- Device paint overwrites from the home cursor without erase-display.
- Tests that currently require `CSI 2J` assert home + glyph instead.

**Non-Goals:**

- A graphical window or extra dependency.
- Changing default Hertz, BRK resume, or `examples/*.asm`.
- Starting the monitor after `.asm` files; that launch path now exits.
- Dirty-row skipping, SGR run-length encoding, or rewriting `examples/main.go` (still uses `ClearTerminal`).

## Decisions

1. **In-place ANSI, not a window.** Flicker is erase-display, not the lack of pixels. A window would need an ADR and a module; keep TTY. Alternative: SDL/ebiten — later if 80×24 SGR is still too heavy.

2. **Home then dump, leave `ClearTerminal`.** `Flush` writes `CSI H` and `FormatTextPage`. Keep `ClearTerminal` for the framed examples runner. Alternative: delete `ClearTerminal` — would change `./examples` in this change.

3. **Keep 1.023 MHz pacing.** Hello still spends real 6502 time on kernal SCROLL. Alternative: raise default Hz — would hide kernal cost and fight ADR 0045’s clock intent.

## Risks / Trade-offs

- [Terminal scrollback / size] → 80×24 overwrite assumes the cursor can return home; a too-small TTY still wraps. Same as today after erase.
- [Hello still “slow”] → Remaining delay is cycle Sync plus kernal work; document `-hz` if the operator wants a faster demo.
- [examples runner still flashes] → Out of scope; `go65` is the TTY path this change cares about.

## Migration Plan

Ship on `main`. Rollback is revert `internal/display` Flush and the two tests that drop `CSI 2J`.

## Open Questions

None.
