# Tasks

## 1. Rendering

- [x] 1.1 Add a glyph accessor for the built-in 8x8 font in `internal/text`, with a test.
- [x] 1.2 Add `Snapshot` in `internal/display` (640×384 text, 640×400 bitmap) and a plain-text page formatter (`$00` as space, trailing spaces dropped), with tests for colors, alpha 0, a non-printable, and a bitmap pixel.

## 2. Launch

- [x] 2.1 Add `-headless`, `-screenshot`, `-cycles` to `parseArgs` (usage text; reject `n` ≤ 0 and `-cycles` without files); tests.
- [x] 2.2 Skip the window in headless mode for file runs, monitor and shell; clear the page for headless sessions; tests that `openTextWindow` is not called and that `GO65_NO_WINDOW` behaves the same.
- [x] 2.3 Headless file runs: ANSI only when stdin and stdout are terminals, else print the final text page (not in bitmap mode); tests.
- [x] 2.4 Bound `runHosted` by `-cycles`; test an endless program, with and without BRK, twice for the same screen.
- [x] 2.5 Write the PNG after the run or session, including on a program error; test file run, shell session, and unwritable path.

## 3. Docs and checks

- [x] 3.1 Write ADR 0084; add it to `docs/adr/README.md` and the AGENTS.md list.
- [x] 3.2 Update README flags and the AGENTS.md note that `go65` launches cannot be used to look things up.
- [x] 3.3 Update deck `glance` (ADR count) and `next`.
- [x] 3.4 Run `make test`, `make lint`, `make bdd`; take a headless screenshot of `examples/hello.asm` and `examples/mandel.asm` and look at both.
