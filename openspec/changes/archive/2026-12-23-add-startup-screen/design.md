# Design

## Context

The ROM has 102 free bytes in pieces of at most 15, and `sh.asm` has 3. Neither can hold a picture or even the code to start one. The shell empties its command queue at cold start (ADR 0106), so the host cannot seed that. `monitor.Host` already has a list of typed keys that the session takes before it asks the window.

The deck page is 1920×1080, so the scale is 1/6 across and 1/5.4 down. That puts the horizon at row 137 and the six cross lines at rows 140, 144, 151, 159, 171 and 188.

## Goals / Non-Goals

**Goals:** a picture made by 6502 code from small tables, and a boot that scripts and tests do not notice.

**Non-Goals:** a splash for the plain monitor (it has no file system to load one from), sound or motion beyond the fade, a general title font, and a pixel copy of the slide.

## Decisions

**A `/bin` program, started by a typed line.** When a window opens, a root is mounted, `/bin/splash` or `/bin/splash.asm` is there and `-nosplash` is not given, `cmd/go65` passes `splash` and Return through a new monitor option that fills the key list. The shell runs it as any command, so keys, interrupts and errors work as usual. The typed line may show for a moment, and the program blanks the page when it ends. Rejected: starting it from ROM or the shell, for lack of room; running it from the host before the shell, as the beep is, which has no frames and no keys; keeping the queue at cold start and seeding it, which echoes the line too and changes ADR 0106.

**Off without a window.** Tests, pipes and `-screenshot` runs are headless and stay as they are. A window run with `-cycles`, `-wav` or `-video` includes the splash; `-nosplash` leaves it out.

**Assembly, assembled by the host.** cc65 or `mcc` would add a compile to the first boot. In native mode a `.asm` file goes through `run`, which echoes a line and takes seconds, so `nativeSource` leaves out `/bin/splash.asm`. `/bin/sh.asm` already works this way.

**Letters from rectangles.** The ten letters needed (`s i x f v e o h t w`) are lists of strokes on a small grid: filled rectangles, with the diagonals of `x` and `v` as stacks of short ones, so that one routine draws and grows every stroke. Corners are cut by leaving out the corner pixels. The shapes are our own, drawn to resemble Orbitron's wide square look, so there is no font file to license. Rejected: a bitmap made from Orbitron, which adds an outside source under the Open Font License and about 1.5 KB of data; the 8×8 font doubled, which looks nothing like it.

**Glow by repeated drawing.** The strokes are drawn three times: 3 pixels larger in the darkest cyan, 1 pixel larger in a middle one, then at size in full cyan. No alpha and no second page is needed.

**Grid ends from a table.** LINE draws nothing if an end is off the page, so the clipped ends of the 29 rays are in the source, mirrored about column 160. The rays use the deck's 28% cyan already mixed with the ground. The faint cyan rise toward the bottom of the page is a ramp of a few slots, one per band of rows.

**Fade by palette.** The picture uses slots from 16 up, all set to the ground color first. After drawing, the slots step to their colors with SETPAL, one step a frame. The rays are about 3,000 LINE pixels at about 390 cycles each, so drawing takes roughly 1.2 to 1.6 seconds, inside the limit of 3 with half a second of fade. The 5 seconds are timed by the interval timer, and BRK latches keys, as in `play.asm`.

**Text that fits 40 columns.** The hires font gives 8 pixels a character, so the slide's texts are shortened:
- top line, cyan: `64 KB - 320 X 200 - 256 COLORS`
- description: `An NMOS 6502 simulator in Go with a` / `kernal, a hex monitor, a vi editor` / `and a small OS, all in 6502 code.`
- tags: `kernal`, `monitor`, `vi`, `mini-C`, and `mini OS` in orange

**Clean up its own slots.** On the way out it writes the gray ramp back to the slots it used, clears the bitmap and the text page, and returns. SYSCLEAR would do most of this, but it makes the next prompt white, unlike a normal boot.

**ADR 0129** records the typed line, the exception from native builds, and the lettering.

## Risks / Trade-offs

- [Every window boot takes a few seconds more] → Any key skips it, and `-nosplash` turns it off.
- [A key typed early for the shell is swallowed by the splash] → Only one key is taken; the rest reach the prompt.
- [`x`, `v` and `w` may look clumsy at this size] → A task compares a screenshot with the rendered slide before the tables are final.
- [The branch `add-nobeep-flag`, PR 115, changes the same lines of `parseArgs`] → Build this on top of it, or after it is merged.
