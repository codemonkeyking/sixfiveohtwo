# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 4 only.

## 1. The picture

- [x] 1.1 Test in `internal/monitor` that `splash` in a root sets bitmap mode and draws the ground, the horizon at row 137, the six cross lines and the mirrored rays in their slots. Then write `examples/bin/splash.asm` with the ground, grid and horizon, following ADR 0049. The test passes.
- [x] 1.2 Test the title: at least 260 pixels wide, centered within 2, strokes at least 3 pixels thick, glow on every side and darker outward. Then add the stroke tables and the three passes. The test passes.
- [x] 1.3 Test that the description and tags read correctly from the page, with one orange tag. Then add them with HCHAR and FRECT. The test passes.
- [x] 1.4 Test that every slot holds the ground color until drawing ends, that the final colors are those of the spec, and that full brightness comes within 3,069,000 cycles. Then add the fade. The test passes.
- [x] 1.5 Compare a `go65 -headless -screenshot` of the picture with the rendered cover slide, side by side, and adjust the tables. The title reads as `sixfiveohtwo` and no text touches the title, tags or page edge.

## 2. The end of the screen

- [x] 2.1 Test a key during drawing, during the fade and while shown, and the end after 5 seconds without one. The key does not reach the prompt. Then add the timer loop and the key checks. The tests pass.
- [x] 2.2 Test that afterwards all 256 palette slots equal those of a new machine, the text page is blank but for a prompt on row 0 in the shell's color, and the bitmap is clear. Then add the cleanup. The test passes.

## 3. The boot

- [x] 3.1 Test in `internal/osfs` that native mode with all tools present loads `/bin/splash.asm` directly and still answers `EBUILD` for another `.asm` file. Then add the exception. The tests pass.
- [x] 3.2 Test a monitor option that types keys before the window's own. Then add it. The test passes.
- [x] 3.3 Test in `cmd/go65`, with the fake window: the splash runs before the first prompt; it does not with `-nosplash`, without the program in the root, headless, without `-root`, or for a file run; `-h` lists the flag. Then add the flag and the check. The tests pass.
- [x] 3.4 Add `features/startup-screen.feature`: `splash` shows the picture, a key returns to the prompt, and the key is not typed there. It passes under Godog.
- [x] 3.5 Write `docs/adr/0129-startup-screen.md` with its lines in `docs/adr/README.md` and `AGENTS.md`, and describe the screen and `-nosplash` in `README.md` and `docs/os.md`. The links resolve.
- [x] 3.6 Update the slides `os`, `examples`, `glance` (ADR count, 6502 lines) and `next`, render them to check the layout, and republish only those files to the deck artifact.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint` and `make bdd`. All pass, and `rom/free_test.go` is unchanged.
- [ ] 4.2 Boot `make run` in a window: the picture fades in, a key leads to a clean prompt, and a second boot left alone ends by itself.
