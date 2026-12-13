# Proposal

## Why

In the text window the monitor prints `* ` and then waits at `RDKEY` with nothing on screen to show where the next character goes or that it is waiting at all. Users cannot tell an idle prompt from a busy or hung machine.

## What Changes

- While the monitor's line reader waits for a key, the cell at the text cursor (`CURCOL`, `CURROW`) shows a block cursor: the monitor's text color with its foreground and background nibbles swapped.
- When the key arrives, the monitor restores that cell's color before it echoes, erases, or ends the line, so no cursor is left behind in the scrollback.
- The cursor follows typing, Backspace, and line wrap, and it appears in assemble line-entry too, since that uses the same line reader.
- Programs started with GO or RUN that call `RDKEY` themselves do not get a cursor; only the monitor's line reader draws one.
- The terminal (non-window) session is unchanged: it writes only COUT bytes, and the terminal draws its own cursor.

## Capabilities

### New Capabilities

### Modified Capabilities
- `hex-monitor`: adds a requirement that the monitor line reader shows a cursor at the input position while waiting for a key and clears it afterwards.

## Impact

- `rom/monitor.asm` (`get_line`): draw and restore the cursor around `JSR RDKEY`; uses a few bytes of free zero page.
- `internal/monitor` and `internal/computer` tests, plus `features/hex-monitor.feature`, gain cursor checks on color RAM at `$D800`.
- No change to the kernal, `RDKEY`, the CPU, or the host pump.
