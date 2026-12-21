# Design

## Context

`vi` indexes columns by byte, and `ik_ch` ignores keys below `$20`. `colcalc` already returns the cursor column in `COLN` (clamped at 255). `insa` inserts one byte and sets carry when the buffer is full. The terminal host delivers Tab as `$09`; `KeyByte` in `internal/display/window/window.go` has no Tab case.

## Goals / Non-Goals

**Goals:**
- Tab in insert mode inserts spaces to the next 4-column stop.

**Non-Goals:**
- Literal TAB display or expansion, configurable width, Tab in replace mode or the `:` command line.

## Decisions

- **Soft tabs, stop width 4.** Columns stay byte indexes, so no display or cursor math changes. Literal TABs were rejected: they need display-column tracking in `colcalc`, `adv_col`, and rendering, and 8-column stops are too wide for 80 columns.
- **Next stop, not always 4.** Count = `4 - (COLN AND 3)` (1 to 4), the usual soft-tab behavior, so text aligns. Call `colcalc`, then `insa` with `$20` that many times, stopping early on carry (full buffer).
- **Column 255 clamp.** Past the clamp `COLN` is not exact, so alignment may be off on lines that long; accepted.
- **Replace mode.** `ins_key` is shared with replace mode; Tab returns early there, so no overwrite semantics are invented.
- **Window key.** Add `fyne.KeyTab` to `KeyByte`, returning `$09`. Fyne takes Tab for focus traversal when nothing is focused, so the window also queues it from `SetOnKeyDown`; a held Tab does not repeat.

## Risks / Trade-offs

- Existing TAB bytes still show as `.`; a follow-up change could add display support.
