# Proposal

## Why

`go65 examples/lorem.asm` looks fast because it fills glyph RAM then RTS, so the TTY paints once. `examples/hello.asm` yields on BRK after each SCROLL/RSCROLL, and each paint currently erases the whole terminal (`CSI 2J`) then dumps 80×24 RGB cells. That blanking is the flicker; rewriting every cell as a long SGR sequence on every frame is the extra lag. A GUI window is not required to fix this.

## What Changes

- Display device paint homes the cursor and overwrites the text page in place instead of clearing the terminal.
- Leave the 1,023,000 Hz clock and BRK-resume loop unchanged; hello still takes real 6502 time for kernal SCROLL, but frames should not flash black.
- Do not add a graphical window, a new module dependency, or a change to `examples/*.asm`.
- After a loaded `.asm` run stops, `go65` exits. The resident monitor starts only when no files are given.

## Capabilities

### New Capabilities

### Modified Capabilities

- `display-device`: painting a dirty page MUST NOT erase the host terminal; it MUST place the picture at the home position so a second frame does not blank first.
- `go-host`: loaded `.asm` files run then exit; the monitor is only for no-file launch.
- `project-readme`: document that `.asm` operands exit instead of entering the monitor.

## Impact

`internal/display` (`Flush`, `ClearTerminal` usage), its tests, and any `cmd/go65` tests that require `CSI 2J`. Processor, clock, and `./examples` stay framed. A pixel window remains a later change if the TTY is still too slow after in-place paint.
