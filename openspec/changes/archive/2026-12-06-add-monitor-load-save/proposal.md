# Proposal

## Why

Deposit and dump already let an operator move a few bytes through the keyboard. A program of any useful size needs to come from, and go back to, a host file. Saving a memory range and loading a file at an address is the usual monitor next step after poke-and-go.

## What Changes

- The monitor gains a save command that writes an inclusive address range to a local file as raw bytes.
- The monitor gains a load command that writes a local file's bytes into memory starting at a chosen address.
- Save and load wrap the 16-bit address space the same way dump and deposit do.
- Save and load do not change accumulator, flags, program counter, or cycle total.
- A failed load or save reports an error and leaves processor and memory unchanged.
- Command grammar follows the existing hex monitor: range dump form for save, start address for load, C64-style `S` and `L`.

## Capabilities

### New Capabilities

- None. File load and save are monitor commands over the existing 64KiB memory, not a separate processor behavior.

### Modified Capabilities

- `hex-monitor`: Add save of a memory range to a file, load of a file at an address, wrap and reject behavior, and include those commands in the valid-command list.

## Impact

- `monitor.js` will parse `S` and `L` and read or write files through `node:fs`. `cpu.js` stays free of I/O.
- `handleLine` stays synchronous so `index.js` does not change its readline loop.
- Unit tests and Cucumber scenarios cover round-trip, wrap, missing files, and rejected syntax.
- No new npm dependencies. An architecture decision record will cover host-file persistence.
- Binary files only; hex-text images, quoted paths with spaces, and a 6502-resident DOS are out of scope.
