# Design

## Context

C programs run from the OS shell at `$0800`. They have a 2 KiB C stack and a heap up to `$C7FF` (docs/c.md). Keys reach `KEYLAT` only at a BRK, so `k_frame()` is how a running program sees input. Pacing comes from `k_wait` (add-kernal-wait). The text page is 80x24 in aux bank 1, glyphs at `$0400`.

## Goals / Non-Goals

**Goals:** a playable, deterministic-enough snake in C that a Godog feature can drive, written in the style of `cplot.c` (header comment, `go65.h` only).

**Non-Goals:** hires graphics, sound, a saved high score, and new kernal routines beyond WAIT.

## Decisions

- **Own state, no screen reads.** A `static unsigned char grid[24][80]` holds empty, wall, body, or food. A ring buffer holds the body cells: `static unsigned char bx[2048], by[2048]`, with head and tail indexes. The field interior is 78x21 = 1638 cells, so 2048 entries never overflow. That is about 6 KiB of BSS, well within memory. Reading glyphs back through `mm_fetch` was rejected: it is slower and couples game logic to drawing.
- **Drawing.** `cell(x, y, ch, color)` does `k_plot`, then `k_setcol`, then `k_chrout`. Walls, the head, the body, and food each get their own packed color. The score is drawn with `cprintf` after `gotoxy(0, 0)`.
- **Speed.** The wait starts at 8 jiffies and a vertical tick waits twice as long, since text cells are taller than wide. The first version (6, same for both axes) was too fast to steer up and down.
- **Tick.** `step(); k_frame(); take key; k_wait(delay); k_frame(); take key; step()...`. The host sleeps off a wait at the next BRK, and it paints before it polls a key. A tick with one frame after its step therefore showed the page one whole tick late: the head on screen was a move behind the real head, which at the vertical 267 ms left no time to turn. The second frame is where the sleep happens and where keys are taken, so the first frame shows each move at once and a key pressed during the wait turns the very next step. Reversal is checked against the last move made, because two keys can arrive in one tick.
- **Seeding.** Count frames while waiting for the first key, and store the count in `RNDSEED` (a zero seed becomes 1 in RND). Food uses `k_rnd() % 78 + 1` for the column and `k_rnd() % 21 + 2` for the row, retrying while the cell is not empty. The modulo bias does not matter here.
- **Game over** waits with `k_rdkey()`, which blocks, and not with frames. That is simpler, and the page was already shown by the last `k_frame()`.
- **Location `examples/bin/snake.c`** makes it run as `snake` through the shell's `/bin/name.c` lookup, like `cplot`.
- **Testing.** Godog on the OS shell with `features/snake.feature` checks the opening screen, steering, a step, and quit, using the existing `I press`, `text bank`, and shell-prompt steps. Scenarios that need N ticks with no key may need a new step ("N frames pass"). Add it to `features/godog_test.go` only if the session harness does not already run a looping program between presses. Seeded food is hard to pin exactly, so the eat scenario seeds `RNDSEED` and pokes the grid, or checks counts (one `*`, `SCORE 1`) rather than positions.

## Risks / Trade-offs

- [cc65 code speed: drawing three cells and running the logic each tick must fit well under a jiffy] → only changed cells are redrawn, never the full field.
- [Feature tests depend on frame and key timing in the harness] → assert on state after presses, not on wall time. `k_wait` runs in cycles, so tests stay deterministic.
