# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 4 only.

## 1. Room in the shell

- [x] 1.1 Add a test that the assembled `sh.asm` ends below `$C800` and logs its free bytes; it passes today with 45.
- [x] 1.2 Return from built-ins with `RTS` and share the failure tail in `examples/bin/sh.asm`. `go test ./internal/monitor` passes unchanged, and the test of 1.1 logs at least 85 free bytes.

## 2. Columns

- [x] 2.1 In `internal/monitor/os_test.go`, test `ls` on the screen: three names on one line, 30 names in three rows of ten, two names of 38 characters on one row with the prompt on the next, no spaces at a row's end, an empty directory, and main memory from `$0A00` to `$BAFF` unchanged. Then add the ROM layout routine at `$FC20` with its name in `include/os.asm`, and the collecting loop in `b_ls`. If the shell is over its size, move `num8` to `$D870`. The tests pass.
- [x] 2.2 Test the fallback: a 39-character name, a directory name of 38 characters plus `/`, and 256 entries each print one name per line, all of them once and in order, while 255 entries print in columns. Then add it. The tests pass.
- [x] 2.3 Test that `ls > file`, `ls | cat`, `ls -l` and `ls` of a file print as before. The tests pass.
- [x] 2.4 Update the expectations for `ls` on the screen in `os_test.go` and `osredir_test.go`, and set the new minimum in `rom/free_test.go` with ADR 0127 as its reason. `go test ./internal/monitor ./rom` passes.
- [x] 2.5 In `features/os-shell.feature`, add scenarios for columns, a redirected and a piped listing, and the long-name fallback, and change the one that expects `a`, `b` and `bin/` on a line each. The feature passes under Godog.

## 3. Records

- [x] 3.1 Write `docs/adr/0127-ls-in-columns.md`, with its lines in `docs/adr/README.md` and `AGENTS.md`. Both links resolve.
- [x] 3.2 Add the bank 1 scratch area and the ROM routine to `docs/memory-map.md`, and the scratch area to `docs/hardware.md` (plain RAM, no hardware). Both give the addresses in the code.
- [x] 3.3 Describe columns, the fallback and the redirected form in `docs/os.md` and `README.md`. The text matches a run of `go65 -headless -root examples` with `ls bin`.
- [x] 3.4 Update the slides `memmap`, `planes`, `os`, `glance` (ADR count, 6502 lines) and `next` where they describe this, render them to check the layout, and republish only those files to the deck artifact.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint` and `make bdd`. All pass.
- [x] 4.2 Take a screenshot of `ls bin` in `examples` with `go65 -headless -screenshot`. The names stand in straight columns with no blank row before the prompt.
