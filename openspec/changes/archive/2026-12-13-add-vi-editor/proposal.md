# Proposal

## Why

Today an `.asm` file can only be changed outside the emulator and then re-run with `go65 file.asm`. A small vi-style editor that runs as 6502 code inside the machine lets the operator open, change, and save source from the monitor, which fits the project's "everything in firmware, host only does I/O" shape.

## What Changes

- New resident 6502 editor ROM (`rom/editor.asm`) loaded by the computer at `$E400`–`$EFFF`, started from the monitor with `E path`.
- Modal, vi-like editing over the 80×24 text page: normal mode (cursor moves, delete, yank/put, open line), insert mode, and a `:` command line (`:w`, `:w path`, `:q`, `:q!`, `:wq`, `:N`).
- Text buffer lives in the aux bank through the existing RAMRD/RAMWRT window (`$2000`–`$9FFF`, 32 KiB), so main RAM and any program the operator deposited are left alone.
- Two new monitor host requests: read a file into the editor buffer and write the buffer back to a file.
- The monitor session today is line-oriented on stdin/stdout and never shows the text page. While the editor is open the host switches the terminal to full screen: raw single-key input, the 80×24 text page painted with ANSI, and terminal arrow sequences turned into arrow key bytes. Leaving the editor restores line mode.
- With no files, `go65` now opens the text window for the monitor when a display is available (as file runs already do), so the monitor and editor run there; the window sends Escape, Backspace, and arrow keys as key bytes.
- New ADR for the editor ROM, its memory placement, and the key codes.

Out of scope: undo, search, multiple buffers, syntax highlighting, assembling or running from inside the editor, files over 32 KiB.

## Capabilities

### New Capabilities
- `asm-editor`: the resident vi-style text editor: modes, cursor movement, editing commands, screen layout, and the `:` command line.

### Modified Capabilities
- `hex-monitor`: adds the `E path` command, the file read/write host requests behind it, the full-screen terminal mode while the editor is open, and running the monitor in the text window.
- `text-window`: adds Escape, Backspace, and arrow keys as key bytes.

## Impact

- New `rom/editor.asm`, embedded by `rom/firmware.go` and assembled by `internal/computer.New`.
- `rom/monitor.asm` (new `E` command), `internal/monitor` (two request codes, full-screen hooks), `cmd/go65` (supplies raw input and the ANSI text painter to the session, keeping stdin handling in launch).
- `docs/memory-map.md`, `docs/adr/` (new record + index), `README.md`, `AGENTS.md` ADR list.
- New Godog feature and Go tests; no new module dependencies.
