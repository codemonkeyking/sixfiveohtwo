# Design

## Context

`cmd_run` in `rom/monitor.asm` stores request 12 at `$28` and calls `YIELD`. The Go host (`internal/monitor/run.go`) assembles the file, runs it in slices, and on stop `applyGoStop` restores the monitor stack, writes the register shadow, and sets `$2D`/`$2E`. Control then returns to `cmd_run`, which jumps to `go_done`. That prints the state line through `COUT` at the program's `CURCOL`/`CURROW` and `PACKCOL`. The window's `$70` default is seeded only by Go in `StartWindow`.

## Goals / Non-Goals

**Goals:** firmware, not Go, restores the monitor's output state after RUN. The monitor color has one ROM-side name.

**Non-Goals:** changing GO (`G addr`) behavior. Moving any other host service into ROM (see the investigation below).

## Decisions

1. **Fix in `cmd_run`, not in Go `finishRun`.** After `JSR YIELD` and the `$2D = $FF` check, `cmd_run` calls a new `run_reset`: `LDA #MONCOL / STA $26`, then `LDA $24 / BEQ out / LDA #$0D / JSR COUT`. Every stop reason (RTS, BRK, unknown, Ctrl+C) passes through this point. The monitor already owns output and the prompt (ADR 0034), so the firmware is the right owner. A Go fix would write `PACKCOL` and call `COUT` from the host, which is the kind of host-side printing this change argues against.
2. **Color before CR.** `COUT`'s CR does not paint cells, so the order matters little. Setting the color first makes any later scroll-then-write use `$70`.
3. **Only when `CURCOL` ≠ 0** (user's choice), so a program that ends with CR gets no blank row.
4. **`MONCOL = $70` in `monitor.asm`**, matching `StartWindow`. A Go test asserts that `StartWindow`'s seed equals the byte `run_reset` loads, so the two values cannot drift apart. Moving the seed into ROM is left to the follow-up below.
5. GO is left as is, though it has the same issue. `run_reset` is a subroutine, so `cmd_g` can call it later with one line.

6. **BRK in RUN is a frame break (host, `stepRun`).** This matches `runHosted` in `cmd/go65`. On `brk`, `stepRun` takes a queued key, or else polls the host without waiting (`tryKey`). It fills `KEYLAT`, treats Ctrl+C or a closed key source as a break, and resumes at `PC`. BRK is one byte with no vector, so `PC` is already past it. When the session pump must not wait (tests via `Type`/`Keys`) and no key is pending, `stepRun` returns so the caller can feed keys. GO keeps BRK as a stop for debugging. `finishRun` clears `KEYLAT`. Otherwise a frame program that reads the latch without clearing it would hand its quit key to the monitor's line reader.
7. **Palette restore lives on the host.** `serviceRun` copies `$E000`–`$E3FF` into `runState`, and `finishRun` copies it back. The ROM has no free bytes for a 16-slot table plus SETPAL calls. A snapshot also keeps palette changes the operator made before RUN, which a default reset would lose.
8. **Framed programs sync only at BRK.** `runHooks.Sync` paces and flushes the window. Calling it after every 8,192-instruction slice showed half-drawn frames (orbits clears the bitmap at frame start), so the window flashed. Once a RUN program has hit a BRK, `stepRun` skips `Sync` on mid-frame slices, as `go65 path` does. Pacing per frame is still exact because the clock catches up on total cycles. `Break` is still polled each slice. Programs that never BRK keep per-slice paints.

## Investigation: host vs. firmware split

The firmware already owns command parsing, the prompt, the cursor, and the GO/RUN reports. Go still does the following, and each could move:

| Host code | Should it be ROM? | Notes |
|---|---|---|
| `StartWindow` blank page + `PACKCOL=$70` + home | **Yes, next.** | A monitor cold-start could do `LDA #MONCOL / STA PACKCOL / JSR KCLS`, giving the color a single source. The terminal path (`Start`) would need CLS to stay harmless there. |
| `printChars`/`printLine` for host errors (S, L, A, RUN) | **Likely.** | Go calls `COUT` once per character. The editor already passes messages through `$0200` (`editor.go`). Host services could do the same and let the monitor print with `print_ax`. |
| `$28` shared by monitor request and kernal `VIDMOD` | **Fix the coupling.** | `applyGoStop` clearing `$28` is what switches a RUN program back to text mode. That works by accident. A separate request byte, with an explicit `KTEXT` call in `run_reset`, would make the switch deliberate. This needs an ADR (zero-page map). |
| GO/RUN stop bookkeeping (`captureGo`, `applyGoStop`, `writeShadow`) | Partly. | A BRK vector handler in the kernal could save registers to the shadow. Slicing, pacing, and Ctrl+C must stay on the host. |
| Line assembler (req 6) and disassembler (req 5) | Possible, costly. | ADRs 0036 and 0037 chose Go. The disassembler is table-driven and portable. The assembler is larger. |
| File I/O, `.asm` assembly, key latch (`FillKey`), screen paint, pacing hooks | **No.** | These are device and host services by nature. |

## Risks / Trade-offs

- A program that leaves `PACKCOL` set to its own value, expecting it to persist into a later `G`, loses it after RUN. This is acceptable because RUN means "run this file and come back".
- Terminal (non-window) sessions also get the CR. That is correct there too, since the terminal also shows the state line run on.
- A RUN program that changes the palette on purpose for later monitor use loses that change. Use GO for that.
- A BRK-framed program that never checks `KEYLAT` runs until Ctrl+C.
