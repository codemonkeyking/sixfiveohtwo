# 62. Monitor A and RUN assemble host .asm files

Date: 2026-12-12

## Status

Superseded by [ADR 0082](0082-minimal-monitor-without-file-commands.md)

## Context

The resident editor (ADR 0059) saves `.asm` files, but the monitor could not assemble one. `L` copies raw bytes into memory, and `go65 file.asm` runs a file only from the shell and exits afterwards. The monitor's `G` runs a program in one go, capped at `GOLimit`. It does not paint the window, pace to `-hz`, or serve RDKEY, so an interactive example run through `G` would sit at its key wait until the cap.

## Decision

- `A path` (request 11) assembles the file with `assemble.AssembleFile`, so `.include` resolves from the file's folder, and prints the origin as `$XXXX`. `A` is recognized only when a space follows, so a bare `A` still examines `$000A`.
- `RUN path` (request 12) assembles the same way and then runs from the origin. The monitor reports the stop as GO does (register line, then BRK, unknown opcode, or interrupt). `$2D = $FF` tells the monitor that nothing ran.
- Both requests restore memory and print the error on one line when assembly fails or would change `$E400`–`$FFFF`.
- RUN does not use GO's runner. The host keeps the run as state on `Host` and runs it in `GOSlice` slices. RDKEY waits on the session's keys, the window is painted at each key wait, and `$28` is 0 (text mode) both when the program starts and when it returns. Because the run is host state, `pump` can return mid-program when the test key queue is empty and continue later.
- `internal/monitor` takes an optional `RunHooks` (`Start`, `Sync`, `Break`, `Done`) through `WithRunHooks`. `cmd/go65` supplies them: the clock paces at `-hz`, the display device flushes after each slice, and Ctrl+C breaks the program. In a terminal, `SIGINT` is caught only while a program runs. In the window, the Ctrl+C shortcut asks `SetInterrupt`'s hook first and quits only when no program is running. The monitor package still does not import the clock or the display.
- `G` keeps its runner unchanged.

## Consequences

- An operator can edit with `E`, write with `:w`, and `RUN` the file without leaving the session.
- The monitor image now ends at `$F7EC`, 3 bytes before the yield RTS at `$F7F0`. The next monitor command needs space freed first.
- A RUN program can overwrite the monitor's zero page or `$0200` line buffer. Only `$E400`–`$FFFF` is guarded.
- RUN leaves the text page as the program drew it. The prompt continues at the kernal cursor.
- Amended 2026-12-12 (change `reset-text-after-run`): when a RUN program stops, the firmware sets `PACKCOL` back to the monitor color `MONCOL` (`$70`) and sends a CR if `CURCOL` is not 0, so the report starts at column 0. The glyphs the program drew stay. The 12 bytes this needed came from sharing one `crout` tail (`LDA #$0D / JMP COUT`), so the image still ends at `$F7EC`.
- Amended 2026-12-12 (same change): BRK no longer stops a RUN program. As in `go65 path`, it ends a frame: the host shows the page, latches a pending key without waiting (`WithTryKey`), and continues. Ctrl+C at BRK breaks. When the program stops, the host puts back the palette `$E000`–`$E3FF` from before the run and clears `KEYLAT`. That happens on the host because the monitor ROM has no free bytes. GO still stops on BRK. After a program's first BRK, the host paces and paints only at BRK and at the end, never in mid-frame, so bitmap programs do not flash.
