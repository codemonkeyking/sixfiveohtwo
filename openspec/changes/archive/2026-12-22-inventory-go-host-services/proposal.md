# Proposal

## Why

Much of what the machine does is still done by Go on the host: the shell's files, pipes and queue, the `.asm` and `.c` build on exec, the bank commands, and the boot-time ROM assembly. The goal is a system that runs natively in 6502 code, with Go left as the CPU, memory, devices and the host's files. We need a reviewed, ranked list of what stays on the host, what should become a syscall, and what should move into 6502 code.

## What Changes

- Review every place the Go host does work a program could do or ask for (`internal/monitor`, `internal/osfs`, `internal/assemble`, `internal/cc`, `internal/computer`, `cmd/go65`, `rom/firmware.go`).
- Give each place one disposition: **keep** (it is the device or the host's files), **syscall** (a named, documented call a program invokes), or **native** (6502 code in ROM or `/bin`).
- Rank the candidates by value and cost, and write the list in `design.md`.
- No code changes. Each accepted candidate becomes its own later change.

## Capabilities

### New Capabilities
<!-- None: an inventory changes no behavior. -->

### Modified Capabilities
<!-- None. -->

## Impact

Planning only. The deliverable is `design.md`. Later changes would touch `rom/shell.asm`, `include/os.asm`, `examples/bin/`, `internal/osfs`, `internal/monitor`, and need ADRs.
