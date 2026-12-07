# Proposal

## Why

The current REPL treats every hex line as instructions to execute immediately. A monitor is the usual first interface on a 6502 machine: inspect memory, poke bytes at an address, and read registers, without running those bytes until a later command asks for it. This JavaScript monitor is the host stand-in for a later 6502-resident monitor.

## What Changes

- **BREAKING**: `index.js` no longer parses a line as a stream of opcodes and calls `executeBytes` on it.
- The program presents a minimal hex monitor inspired by the Apple IIe monitor and the C64 machine-language monitor.
- An operator can display one location or a range of memory as hex.
- An operator can deposit hex bytes starting at a chosen 16-bit address.
- An operator can print the current processor state (registers, flags, program counter, cycle total).
- A rejected command leaves processor and memory unchanged and reports an error.
- This change does not add assemble, disassemble, or run-from-address commands.

## Capabilities

### New Capabilities

- `hex-monitor`: A command-line monitor that inspects and writes 64KiB memory and prints processor state, without executing typed bytes as instructions.

### Modified Capabilities

- None. Instruction execution, cycle counting, and pull-request checks stay as specified.

## Impact

- `index.js` keeps stdin, stdout, and the readline loop; it will dispatch monitor commands instead of executing hex lines.
- New monitor command handling lives in a module the processor does not import, so `cpu.js` stays free of I/O.
- Unit tests and Cucumber scenarios cover dump, deposit, register display, wrap, and reject-without-mutation.
- `formatState` and the public CPU API remain the source of the register line.
- No new runtime dependencies. A later rewrite of the same commands in 6502 assembly is out of scope.
