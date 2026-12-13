# Tasks

## 1. Firmware and host plumbing

- [x] 1.1 Add `rom/editor.asm` at `$E400` with an entry that turns RAMRD/RAMWRT on, clears the page, and returns with them off; embed it in `rom/firmware.go`, assemble it in `computer.New`, and add a `rom/firmware_test.go` check that the image ends at or before `$EFFF` (`make test`)
- [x] 1.2 Add the monitor `E path` command (and the `E`-without-path error) that JSRs `$E400`; verify with a `hex-monitor.feature` scenario and a monitor test that `:q` returns to `*`
- [x] 1.3 Serve request 7 (open) and 8 (write) in `internal/monitor`: CR-before-LF drop, 32768-byte limit, new-file status, host error text in `$0200`; write through `cpu.Store` so bytes land in aux; unit tests cover each status and that main `$0C00`–`$D7FF` is unchanged
- [x] 1.4 Add the `Screen` hook (`Enter`/`Paint`/`Leave`) to `monitor.Host`, serve requests 9/10, mute COUT tracing and paint after each key in screen mode; test with a fake terminal that records calls
- [x] 1.5 Use an ANSI `Screen` in `monitor.Start` (which already reads stdin raw) with the `ESC [ A–D`, Backspace, and lone-ESC translation; table test for the translator in `internal/monitor`, and check `make test` keeps 90% on `cmd/go65`
- [x] 1.6 Write ADR 0059 (editor ROM, aux buffer, request codes 7–10, terminal hook), add it to `docs/adr/README.md` and the AGENTS.md list, and update `docs/memory-map.md` for `$E400`–`$EFFF` and `$0300` (yank register)

## 2. Editor display and movement

- [x] 2.1 Gap buffer core in `rom/editor.asm` (insert, delete, move gap, line start/end scan) plus open via request 7; Go test opens a two-line file and checks rows 0–1 and the status line (`asm-editor`: shows the file, missing file, oversized file)
- [x] 2.2 Status line (path, line number, `[+]`, `[new]`, `-- INSERT --`, messages) and cursor highlight via color RAM; test reads row 23 glyphs
- [x] 2.3 `h j k l`, arrow bytes, `0`, `$`, `gg`, `G` with column clamping; tests for each scenario under "Normal mode moves the cursor" and the jump requirements
- [x] 2.4 Vertical and horizontal view scrolling and `.` for non-printable bytes; tests for the 50-line scroll and a 100-character line

## 3. Editing and commands

- [x] 3.1 Insert mode: `i a I A o O`, printable insert, Return split, Backspace join, Escape back to normal; tests for the type-then-escape and backspace-join scenarios
- [x] 3.2 `x`, `dd`, `yy`, `p`, `P` with the `$0300` line register, and `buffer full` refusal; tests for delete line, duplicate line, and full buffer
- [x] 3.3 `:` command line with `:w`, `:w path`, `:q`, `:q!`, `:wq`, `:N`, Escape, and `unknown command`; tests write to a temp dir and check file bytes and status text
- [x] 3.4 Add `features/asm-editor.feature` with the open, edit, write, and quit scenarios wired through the Godog steps (`make bdd`)
- [x] 3.5 Document the editor keys and `E` command in `README.md` and verify the documented session works by hand with `go run ./cmd/go65` in a terminal

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, and `make bdd` together and confirm all pass with coverage gates met
- [x] 4.2 Edit `examples/hello.asm` in the editor end to end (open, change a string, `:wq`, then `go run ./cmd/go65 examples/hello.asm`) and confirm the change runs; leave the example unchanged afterwards

## 5. Monitor in the window (added after review)

- [x] 5.1 Paint the editor in fixed light gray on black (`$70`, cursor `$07`) because `$26` is black on black after reset; editor color test passes
- [x] 5.2 Map Escape, Backspace, and arrows in the text window (`window.KeyByte`) and verify with `TestKeyByteMapsEditingKeys`
- [x] 5.3 Open the text window for no-file sessions in `cmd/go65` and run `monitor.StartWindow` there; `TestMonitorRunsInWindow` edits a file through a fake window with no terminal output
- [x] 5.4 Update ADR 0059, README, and specs for the window session, and rerun `make test`, `make lint`, `make bdd`

## Workflow follow-up

- Archive the change after the PR is merged.
