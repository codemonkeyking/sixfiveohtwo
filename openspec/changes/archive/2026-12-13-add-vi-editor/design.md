# Design

## Context

- The monitor (`rom/monitor.asm`, `$F000`–`$F7FF`) asks the host for services by storing a request code at `$28`, the path or arguments in the `$0200` line buffer, and calling the yield RTS at `$F7F0`. `internal/monitor` serves codes 1–6 (GO, save, load, disassemble, assemble, quit). `$28` is also VIDMOD, so request 1 already overlaps "bitmap" in the display device.
- A monitor session (`go65` with no files) is line-oriented: stdin is read a line at a time and COUT bytes are traced to stdout. Only file runs create `display.Device` (ANSI repaint of `$0400` text) or the Fyne window. `cmd/go65` owns stdin and `tty.Raw` (AGENTS.md).
- RDKEY returns 7-bit keys. Free main RAM: `$E400`–`$EFFF` (3 KiB) and `$0C00`–`$D7FF` (programs). The RAMRD/RAMWRT soft switches map CPU `$2000`–`$9FFF` onto 32 KiB of aux page 1; `cpu.Load`/`cpu.Store` go through that mapper.

## Goals / Non-Goals

**Goals:** a vi subset small enough for 3 KiB of 6502; host code stays a file and terminal adapter; every editor behavior testable by feeding keys to `internal/monitor` without a real terminal.

**Non-Goals:** counts (`3dd`), word motions, undo, search, a generic full-screen API for user programs.

## Decisions

1. **Editor is 6502 firmware at `$E400`.** `rom/editor.asm`, embedded next to the monitor and assembled by `computer.New`. Entry `$E400` is a JSR from the monitor's `E` handler; it returns with RTS. Alternative: a Go-side editor painting the page directly; rejected because it would put command logic in the host, which ADR 0034 moved into firmware. If the image outgrows `$EFFF`, the assembler build test fails and the overflow moves to `$DF80`–`$DFFF` before cutting features.

2. **Buffer is a gap buffer in aux page 1.** The editor stores `$C003`/`$C005` (RAMRD/RAMWRT on) for the whole session and `$C002`/`$C004` before returning, so `$2000`–`$9FFF` is 32 KiB of aux and main `$0C00`–`$D7FF` is never touched. Text before the cursor sits at the low end, text after at the high end; an insert or delete at the cursor is O(1), moving the cursor moves bytes across the gap. Zero-page state lives in `$60`–`$8F` (the monitor owns `$1F`–`$3C` and `$4F`–`$59`) (gap start/end, top line, cursor line/column, left column, mode, dirty, register length); the line register (yank) is 256 bytes at `$0300`–`$03FF` (free RAM), so a yanked line longer than 255 bytes is cut. Alternative: array of line pointers; rejected as too costly to keep up to date in 6502.

3. **Two new host requests.** `7` open: path in `$0200`; host reads the file, drops CR before LF, refuses > 32768 bytes, drops one trailing LF, writes the text through `cpu.Store` at `$A000-len` so the cursor starts at the gap with the text after it (RAMWRT is already on), and returns length in `$2A`/`$2B` and status in `$29` (`0` ok, `1` new file, `2` error with the message left in `$0200` NUL-terminated). `8` write: the editor first moves the gap to the end so text is `$2000`..`$2000+len`, sets the length in `$2A`/`$2B`; host appends LF if missing and writes the file, status as above. Request codes go past 6 so they never read as VIDMOD 1.

4. **Full screen through a `Screen` hook in `internal/monitor`.** The monitor session already reads stdin raw (`tty.Raw` in `monitor.Start`), so only output changes. `Host.Screen` (`Enter()`, `Paint(*cpu.CPU)`, `Leave()`) defaults to `ANSIScreen` on the session output in `Start` and is nil under `Attach`, so tests drive the editor without a terminal. Requests `9` and `10` switch screen mode; the host paints before it waits for each key and mutes COUT tracing while the editor is open. Earlier drafts built this in `cmd/go65`; it moved because `Start` already owns the session's input and output.

5. **Key translation in the host.** The session reader turns `ESC [ A/B/C/D` (and `ESC O A–D`) into `$10/$0E/$15/$08` when the whole sequence is already buffered, and `$08`/`$7F` into `$7F`; a lone `ESC` stays `$1B`. Terminals send a sequence in one write, so no timer is needed. Keys stay 7-bit so RDKEY is unchanged.

6. **Screen drawing.** The editor writes glyph and color RAM directly for all 24 rows and redraws the whole page after every key (about 40,000 instructions), which keeps the code small and never calls CHROUT, so nothing is traced to stdout. Cells are light gray on black (`$70`) and the cursor cell is `$07`; `$26` is not used because it is `$00`, black on black, after reset.

7. **Monitor in the window.** Added after review: `cmd/go65` opens the text window for a no-file session when it can, and `monitor.StartWindow` runs the same pump with keys from the window, output discarded, and a `Screen` that flushes the display device before every key wait. It seeds `$26` and color RAM with `$70` because reset leaves them black on black. The window maps Escape, Backspace, and arrows to the same bytes as the terminal translator. Without a display the terminal path is unchanged.

8. **ADR 0059** records the editor ROM placement, aux-bank buffer, request codes 7–10, and the terminal hook.

## Risks / Trade-offs

- [3 KiB is tight for the command set] → keep commands in a dispatch table; size test in `rom/firmware_test.go` fails CI if the image passes `$EFFF`.
- [Aux page 1 is the bitmap's first half; a program in GRAPH mode loses its picture after an edit] → documented; the editor restores TEXT mode on entry.
- [A slow link can split an arrow sequence across reads] → it then reads as Escape plus two keys; hjkl always works.
- [Display device marks writes to `$2000`–`$9FFF` dirty, so every buffer write requests a repaint] → painting happens once per key anyway; acceptable.
- [Whole-page ANSI repaint per key may flicker on slow terminals] → repaint only when the device is dirty (existing behavior).

## Migration Plan

Additive: no existing command or address changes. Rollback is reverting the change; `$E400`–`$EFFF` returns to free RAM.
