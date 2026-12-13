# Proposal

## Why

When a `RUN` program returns, the monitor prints its state line straight after whatever the program wrote. If the program stopped mid-line or changed `PACKCOL`, the state line and the next `* ` prompt run on from the program's last character and keep the program's colors. A review of how the Go host, the CPU, and the monitor ROM split their work also found that the window's default text color lives only in Go (`StartWindow`). The firmware has no way to restore that color itself.

## What Changes

- **Fix:** BRK no longer stops a `RUN` program. As in `go65 path`, BRK is a frame break: the page is shown, a pending key goes into `KEYLAT`, and the program continues. Programs like `orbits`, `life`, `mandel`, and `wheel` rely on this and exited at once before.
- When a `RUN` program stops (RTS, unknown opcode, or Ctrl+C), the monitor host puts back the palette table `$E000`–`$E3FF` from before the run. Programs such as `orbits` rewrite slot 7, which `$70` text uses.
- After a `RUN` program stops (RTS, unknown opcode, or Ctrl+C), the monitor firmware sets `PACKCOL` to the monitor text color `$70` (light gray on black). If `CURCOL` is not 0, it then sends a CR through `COUT`. Both happen before the state line.
- The monitor text color becomes a named constant in `rom/monitor.asm`. `StartWindow` keeps seeding `$70`, and a test pins that the two values match.
- `RUN` that fails to assemble ($2D = `$FF`) is unchanged: nothing ran, so nothing is reset.
- The design records the host/firmware investigation: which Go services could move into the kernal or monitor ROM, and which should stay on the host. Moving them is out of scope here.

## Capabilities

### New Capabilities

### Modified Capabilities
- `hex-monitor`: BRK in RUN continues like `go65 path`. RUN returns on a fresh line in the monitor text color and restores the palette.

## Impact

- `rom/monitor.asm`: `cmd_run` and a new monitor-color constant.
- `internal/monitor`: `run.go` (BRK frames, palette snapshot) and a non-blocking key poll (`WithTryKey`, plus the terminal key channel in `Start`).
- `cmd/go65`: passes the window's `TryRead` to the session.
- `features/hex-monitor.feature`: a RUN scenario for the newline and color.
- No change to the public CPU API, memory model, or Go dependencies. No ADR needed, though ADR 0062's consequences may gain one line.
