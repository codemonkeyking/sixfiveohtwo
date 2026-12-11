# Proposal

## Why

Demos that fill the page then wait on RDKEY never show palette animation: the picture is static, and a blocking key wait cannot exit mid-cycle. Operators need a sample that paints one solid color and walks the palette through a hue wheel until any key ends the run.

## What Changes

- Add `examples/wheel.asm`: fill 80×24 with packed color `$00` (one palette slot as both fg and bg), then loop SETPAL on that slot through a color-wheel table, BRK each step so the window paints, and RTS when `$27` is set.
- On file-run BRK, `go65` MUST try a non-blocking key into `$27` so a press at any frame exits without waiting for RDKEY.
- README and Makefile name `make wheel` / `examples/wheel.asm`.

## Capabilities

### New Capabilities

- (none)

### Modified Capabilities

- `text-display`: runnable color-wheel example that fills one color and SETPALs until a key.
- `go-host`: BRK during a file run peeks a key without blocking GO.
- `keyboard-device`: non-blocking fill from the window (and TTY when possible).
- `project-readme`: name the wheel example.

## Impact

`examples/wheel.asm`, `cmd/go65` BRK path, `internal/keyboard` TryFill, Makefile, README. No new modules. SETPAL and CLS stay as they are.
