# Proposal

## Why

The shell hands every typed line to the Go host (request 27), which splits it at `|`, pulls out `<` and `>` with their paths, and keeps the stage list in Go (`internal/monitor/pipeline.go`). Parsing is work 6502 code can do, and moving it is a step toward a system that runs natively with Go left as the CPU, memory, devices and host files (`inventory-go-host-services`, backlog item 6).

## What Changes

- `rom/shell.asm` splits the line at `|`, extracts `<` and `>` and their paths, and checks the line, printing the same error messages as today.
- The shell keeps the stage list (commands and redirect paths) in memory a program cannot overwrite, and starts each stage itself.
- Opening and closing redirected streams stays a host call. Request 27 shrinks to "open this stage's redirects" and request 28 to "end this stage"; the Go parser and stage list are removed.
- Bank 1 above `$1700` stops being held back for sprites; the stage list takes `$FC00`–`$FFFF`.
- Behavior seen by the operator does not change.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `os-shell`: the shell parses pipelines and redirects itself and runs the stages in order.
- `aux-banks`: bank 1 is no longer reserved for sprites, and the OS owns `$FC00`–`$FFFF`.

## Impact

`rom/shell.asm`, `include/os.asm`, `internal/monitor/pipeline.go` and `osreq.go`, the `os-shell` and `standard-io` features, and a new ADR (it supersedes the host-parsing part of ADR 0068). The `docs/deck/` slides `os` and `syscalls` and the `glance` numbers need updating.
