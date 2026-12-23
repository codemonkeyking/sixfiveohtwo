# Tasks

Write each task's test first and see it fail for the expected reason. Run only the affected scenarios while working and the full gates in group 5. Run `make clib` once before starting gates side by side, because each gate rebuilds it.

## 1. mcc

- [x] 1.1 Scenarios for a prototype of nine and of ten parameters; then raise `MAXPARAMS` to 9. The scenarios pass and the cc65 build of `mcc` still links.
- [x] 1.2 Scenario for two static locals whose labels share 20 characters; then give static locals labels that cannot be cut. The scenario passes, `mcc` still links and the self-compile scenario passes.

## 2. Header split

- [x] 2.1 Rename the present mcc header to `go65sys.h`/`go65sys.asm`, add `include/go65sys.h`, have `clib` install it, and point `mcc.c`, `cpp.c`, `asm.c`, `cc.c` and `make.c` at it. Add the files to the lists in `features/godog_test.go`. The mini-C, cpp, make and asm scenarios pass unchanged.

## 3. Macros

- [x] 3.1 Scenarios for a register name, a header with no `.def`, the same header from two files, and an error line after the include; then have `cpp` read `/lib/mcc/name.def`. They pass, and so does the scenario that compares the two builds of `cpp`.
- [x] 3.2 Go test that `go65.def` has the macros of `include/go65.h` with the same values, leaving out those of non-goal functions by name; then write `go65.def`. The test passes.

## 4. Bindings

- [x] 4.1 Go test that the prototypes of both headers agree; then write the new `go65.h`. The test passes.
- [x] 4.2 Scenarios for the text, palette, key, random and wait functions; then add them to `go65.asm` with the shared argument helper. The scenarios pass.
- [x] 4.3 Scenarios for hires, shapes, sprites and turned sprites, checking bytes on the page and the refused cases; then add them. The scenarios pass.
- [x] 4.4 Scenarios for the math functions (`long` arguments, `rem` as NULL, a zero divisor), block copy and print, and `.wav` playback; then add them. The scenarios pass.
- [x] 4.5 Scenarios for `mm_fill`, `mm_move`, `mm_copy`, `mm_rect` and `mm_rectkey`, with a bad bank; then add them. The scenarios pass and `go65.asm` assembles to at most 1,500 bytes, checked by a test.
- [x] 4.6 Scenario that `cc -o carols.img carols.c` builds, and a Go test in `internal/cc` that both builds store the same periods and gates on every tick of the first song and quit on a key; then fix what they find. Both pass.
- [x] 4.7 Update `docs/mini-c.md` (header, `.def` files, limits; it still says 250 functions and globals where the code allows 210) and `docs/c.md`. The names and limits agree with the code.

- [x] 4.8 Asked for by the user on the way: let a name before `=` have any length in both assemblers, except the name of an instruction; ADR 0124 supersedes ADR 0074. The `asm` scenarios and `internal/assemble` tests pass.

## 5. Records and integration

- [x] 5.1 Write the ADR (`.def` files, `<go65sys.h>`, one `go65.asm`) with the next number and list it in `docs/adr/README.md` and `AGENTS.md`. Add `xmas.c` under `cc` to `docs/backlog.md` with the measured sizes.
- [x] 5.2 Update the deck slides `examples`, `glance` and `next`, and republish the changed files. The live artifact shows them.
- [x] 5.3 Run `make test`, `make lint` and `make bdd`; all pass.
- [ ] 5.4 In `make run`, enter `cc -o carols.img carols.c` and `./carols.img` in `/bin` for the user to hear.
