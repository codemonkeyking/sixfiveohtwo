# Proposal

## Why

The window title is always `sixfiveohtwo`, so nothing shows which program is loaded. After `RUN examples/hello.asm` the title should say `sixfiveohtwo - hello`.

## What Changes

- A file that assembles through the monitor's `A path` or `RUN path`, or through `go65 file.asm`, sets the window title to `sixfiveohtwo - <name>`. `<name>` is the file's base name without its extension. When go65 is given several files, the first one names the window, because it also supplies the GO origin.
- The title stays until the next file assembles. A file that fails to assemble leaves the title unchanged.
- A terminal session has no window and nothing changes.

## Capabilities

### New Capabilities

### Modified Capabilities

- `text-window`: the window title names the loaded program.

## Impact

- `internal/display/window`: a `SetTitle` method.
- `internal/monitor`: a `WithTitle` option called after `A`/`RUN` assemble a file.
- `cmd/go65`: passes the window's title setter to the monitor and sets it for launch files.
- Tests in those packages. There is no change to firmware, memory, or the CPU.
