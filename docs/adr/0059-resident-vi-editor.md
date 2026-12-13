# 59. Resident vi-style editor at $E400 with an aux gap buffer

Date: 2026-12-13

## Status

Accepted

Placement superseded by [ADR 0065](0065-lightweight-os.md): the editor is now the `/bin` program `vi`.

## Context

Changing an `.asm` file meant leaving the emulator. The monitor already keeps command logic in 6502 firmware and asks the host only for file and GO services through request codes at `$28` and the yield RTS at `$F7F0` (ADR 0034). A monitor session is line-oriented: COUT bytes are traced to stdout and the 80×24 text page is never shown. Main RAM `$0C00`–`$D7FF` holds operator programs, and `$E400`–`$EFFF` was free.

## Decision

- Add `rom/editor.asm`, a modal vi subset assembled by `computer.New` at `$E400` after the monitor. The monitor command `E path` jumps there; the editor returns with RTS. `rom/firmware_test.go` fails if the image reaches `$F000`.
- Keep the text in a gap buffer at CPU `$2000`–`$9FFF` with RAMRD and RAMWRT on, which is 32 KiB of aux page 1. Main RAM is never written. Editor state lives in zero page `$60`–`$8F`, the yank register at `$0300`–`$03FF`, and the path at `$0B80`–`$0BFF`. The buffer holds no trailing LF; lines split on LF.
- Add host requests: `7` opens the path in `$0200` (status `$29`: 0 ok, 1 new, 2 error with text in `$0200`; length `$2A`/`$2B`; text stored at `$A000 - length`, CR before LF and one trailing LF dropped, more than 32768 bytes refused). `8` writes `$2000`..`$2000+length`, adding a final LF. `9` and `10` enter and leave full screen. Codes start at 7 so `$28` never reads as VIDMOD 1.
- In full screen `internal/monitor` mutes COUT tracing and calls a `Screen` (`Enter`, `Paint`, `Leave`) before it waits for each key. `monitor.Start` uses `ANSIScreen` on its output; `Attach` leaves it nil so tests feed keys without a terminal. The session already reads stdin raw.
- With no files, `cmd/go65` opens the text window when it can and runs `monitor.StartWindow`: keys come from the window, nothing is traced to stdout, the display device flushes before each key wait, and `$26` and color RAM start at `$70` (light gray on black). Without a display the terminal session is unchanged.
- Key bytes stay 7-bit: Left `$08`, Right `$15`, Up `$10`, Down `$0E`, Escape `$1B`, Backspace `$7F`. Terminal `ESC [ A`–`D` (or `ESC O`) that arrive in one read become one arrow key, and terminal `$08` becomes `$7F`. The text window sends the same bytes for Escape, Backspace, and the arrows.
- The editor redraws all 24 rows into glyph and color RAM after every key and paints every cell light gray on black (`$70`), marking the cursor as `$07`. It does not use `$26`, which is `$00` (black on black) after reset.

## Consequences

- The monitor and editor run in the text window on a desktop and full screen in a terminal otherwise, with the same firmware.
- Opening the editor overwrites aux page 1, so a GRAPH-mode picture is lost.
- Columns saturate at 255 and a yanked line keeps 255 bytes. Undo, search, and counts would need more of the 3 KiB budget (the image ends near `$ECF6`).
- A full redraw per key costs about 40,000 instructions, cheap at host speed.
