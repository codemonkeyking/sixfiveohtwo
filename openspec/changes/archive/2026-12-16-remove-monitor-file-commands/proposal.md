# Proposal

## Why

The `$F000` monitor ROM has 65 bytes free before the yield at `$F7F0`, and its `A`, `RUN`, `L` and `S` commands are file services the host performs. A minimal monitor in the style of the Woz Monitor does not need them.

## What Changes

- **BREAKING** Remove the monitor commands `A path`, `RUN path`, `L [addr] path` and `S start.end path`, with their ROM code and host side. Such a line is then rejected as an invalid command. Bare `A` still examines `$000A`, and `address: instruction` still assembles.
- Record the comparison with other monitors (Apple ][+, Woz Monitor, a C64 monitor) and the ROM bytes freed in a new ADR.
- Unchanged: `go65 file.asm`, and the shell's `mon path`, `./file` and `/bin` programs, which have their own load services. The backlog item assumed the shell used the monitor's; it does not.
- Consequence: a monitor-only session (`go65` with no files and no `-root`) can no longer load or save files.

## Capabilities

### New Capabilities

### Modified Capabilities
- `hex-monitor`: the file commands are removed and rejected.
- `firmware-rom`: the `L` firmware-range refusal is removed.
- `text-window`: the title no longer comes from `A` or `RUN`.
- `os-shell`: BRK frame behavior is stated without reference to `RUN`.
- `project-readme`: the command list drops save, load and assemble-a-file.

## Impact

`rom/monitor.asm`, `internal/monitor`, `features/`, Go tests in `internal/monitor` and `cmd/go65`, `README.md`, `docs/` (ADR, backlog, os.md, deck).
