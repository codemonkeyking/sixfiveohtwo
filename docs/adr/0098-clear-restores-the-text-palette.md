# 98. clear restores all 16 text palette slots

Date: 2026-12-20

## Status

Accepted

## Context

`clear` put palette slots 0 and 15 back to black and white, the hires slots 16–255 to the gray ramp, blanked the page, and showed its prompt in white on black ([ADR 0065](0065-lightweight-os.md)). Every later prompt is drawn in the shell color `$70`, which is slot 7. `life.asm` redefines slots 1–15, so after `./life.asm` and `clear` the first prompt looked right and the following ones came back in the program's green.

## Decision

`clear` sets all 16 text palette slots to the host's default text palette (`internal/text` `defaultPalette`), kept as a 64-byte table in `rom/shell.asm`, then the hires slots, the page and the prompt as before. Output redirected to a file or a pipe is still left alone.

## Consequences

- After `clear`, the shell's own colors are the boot colors whatever a program left behind.
- The table repeats the Go default; the monitor test `TestShellClearResetsColorsToWhiteOnBlack` and a feature check slots 1, 7 and 15, so a change to one must change the other.
- The shell ROM grew by about 60 bytes.
