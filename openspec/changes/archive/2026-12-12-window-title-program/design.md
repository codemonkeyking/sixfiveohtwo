# Design

## Context

`window.Open` creates the Fyne window with the fixed title `sixfiveohtwo`. Monitor `A`/`RUN` run in `internal/monitor` (`serviceAssemble`, `serviceRun`, both through `assembleFile`). go65 loads launch files in `startWithFiles` and passes options to the monitor via `startSession`/`monitor.Start`. Calls into the window from other goroutines go through `fyne.DoAndWait`, as `Paint` does.

## Goals / Non-Goals

**Goals:**
- Title follows the last file that assembled, in both the monitor and go65 launch.

**Non-Goals:**
- Showing the path, a running/stopped state, or the title in a terminal session.
- Resetting the title when the program ends or when memory changes by `L` or a deposit.

## Decisions

1. **`monitor.WithTitle(func(name string))`.** This option sits beside `WithRunHooks` and `WithTryKey`. After `assembleFile` succeeds for `A` or `RUN`, the host calls it with `strings.TrimSuffix(filepath.Base(path), filepath.Ext(path))`. Keeping only the file name in the monitor package means it never imports Fyne (ADR 0047), and a test can record the calls.
2. **`(*Screen).SetTitle(name)`.** The window formats `sixfiveohtwo - <name>` (an empty name restores `sixfiveohtwo`) and sets it inside `fyne.DoAndWait` after `ready`. The window owns its title text.
3. **go65 wiring.** An optional `titler` interface (`SetTitle(string)`) is checked on the window, as `interrupter` and `TryRead` are now. When it is present, go65 passes `WithTitle` to the monitor session and calls it for the first launch file after it loads.

## Risks / Trade-offs

- [A title call before the Fyne app starts] → `SetTitle` waits on `ready`, like `Paint`.
- [Long file names] → no truncation; the OS window manager handles overflow.
