# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 7 only.

## 1. Memory manager

- [x] 1.1 In `internal/computer/mm_test.go`, test that `$0860`–`$0865` read back and are devices, and change the bad-command test from 5 to 9; then add the registers in `mm.go` and `IsDevice`. `go test ./internal/computer` passes.
- [x] 1.2 Test commands 5 and 6 (overlap both ways, wrap, length 0, dropped I/O-page and ROM bytes, bank registers ignored, no added cycles); then add them. Tests pass.
- [x] 1.3 Test commands 7 and 8 (bank to bank, main source, two strides, 0 rows, 0 length, overlap with equal strides, key skipped, refused banks, `OnVideo` called); then add them. Tests pass.
- [x] 1.4 Name the registers and commands in `include/kernal.asm`, with a test that assembles a program using them. Update `docs/memory-map.md` and `docs/hardware.md` (slot `$0860`, row counter, stride adders, comparator, stall). Test passes, and both documents match the table in design.md.

## 2. Kernal block entries

- [x] 2.1 Test that `$E400`, `$E403`, `$E406` and `$E409` hold JMPs and that nothing else uses `$E400`–`$E7FF`; test MCOPY and MFILL. Then add the table and the two routines to `rom/kernal.asm`. Tests pass.
- [x] 2.2 Test PRINT against a COUT loop on random strings and cursors, plus line feed, a string over 256 bytes, a scroll in the middle and a cursor column past 79; then add PRINT with its run routine. Tests pass.
- [x] 2.3 Test PRINTN (length 0, embedded NUL, no terminator) and both entries with output redirected and held; then add PRINTN. Tests pass.
- [x] 2.4 Name the entries in `include/kernal.asm` and describe them in `docs/kernal.md`, with the RAMRD warning; add a Godog scenario that prints a string through `KPRINT`. The scenario passes.

## 3. Faster existing routines

- [x] 3.1 Add a cycle test for CHROUT (at most 150) and one that X and Y are kept with and without a scroll; then rewrite CHROUT with the row table. The new and existing text tests pass.
- [x] 3.2 Add a cycle test for a 74-character line through PRINT (at most 2,000) and WRAP (at most 9,700); then send WRAP's words through the run routine. The new and existing WRAP tests pass.
- [x] 3.3 Record HCHAR's current pixels for all glyphs, both modes, all four edges and `BANKSEL` 0–3, and add a cycle test (at most 4,000); then rewrite its rows with one-row rectangles. Pixels match and the cycle test passes.
- [x] 3.4 Lower the pins in `rom/free_test.go` by exactly the bytes used and note ADR 0116 there. `go test ./rom` passes.

## 4. C library

- [x] 4.1 Test C programs that use `k_print`, `k_printn`, `k_mcopy`, `k_mfill`, `mm_rect` and `mm_rectkey`; then add them to `include/go65.h` and `lib/go65/kernal.s`, and describe them in `docs/c.md`. Tests pass.
- [x] 4.2 Test `printf` and `write` on the screen, redirected, and within 3,000 cycles for 74 characters; then send console `write()` through PRINTN. Tests pass.
- [x] 4.3 Send mini-C `puts` in `examples/lib/mcc/stdio.asm` through PRINT. The existing mini-C tests and the C testsuite pass.

## 5. Programs

- [x] 5.1 Send `puts` and `pbuf` in `examples/bin/sh.asm` and the loop in `echo.asm` through the block entries, keeping the registers their callers rely on. Existing shell, `cat` and redirection tests pass, and the shell still ends below `$C800`.
- [x] 5.2 Measure the cycles of one `show_train` step on the current code, then test that a step uses one command and gives the same page at the left edge, the middle and the right edge; then replace the loop in `examples/bin/xmas.c`. The new and existing Christmas tests pass.
- [x] 5.3 Run `orbits`, `clock`, `xmas` and `lorem` with `-headless -screenshot`, or their tests, before and after. The pictures match at the same program state, and any changed pace is fixed.

## 6. Records

- [x] 6.1 Write ADR 0116 (kernal entries at `$E400`, NUL and counted strings, commands 5–8, slot `$0860`) with a table of measured cycles before and after for CHROUT, COUT loop, PRINT, WRAP, HCHAR, C `write` and the train step. List it in `docs/adr/README.md` and `AGENTS.md`.
- [x] 6.2 Update the deck slides `memmap`, `kernal`, `kcall`, `mmwhy`, `mmregs`, `hwmap`, `hwfind`, `examples`, `glance` and `next` where they changed, and republish those files. The live artifact shows them.

## 7. Integration

- [x] 7.1 Run `make test`, `make lint` and `make bdd`; all pass.
- [x] 7.2 Run `make run`: `ls`, `cat` of a long file, and `xmas` look right in the window.

## 8. Added after review

- [x] 8.1 `xmas`: test, then draw a shining Christmas star and shooting stars with the keyed rectangle copy.
- [x] 8.2 Window: test, then lay the window out only when the screen mode changes, and drop a clock lag over 100 ms, so the train moves evenly.
