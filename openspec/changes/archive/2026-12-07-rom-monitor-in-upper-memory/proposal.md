# Proposal

## Why

The hex monitor is still a JavaScript stand-in. ADR 0008 already says the later monitor lives in 6502, the way the Apple ][ MON sits in high ROM and reads the keyboard through `RDKEY` instead of the host parsing each line.

## What Changes

- Load a monitor routine into upper memory at `$F000`–`$F7FF` and enter it for operator commands. It prompts with `*`, reads the command line by calling kernal `RDKEY`, and prints through `COUT`.
- Add kernal `RDKEY` at `$FD0C` (Apple ][ address; that byte is free in the current image). It returns the next host key in A. The processor stays free of stdin.
- Keep today’s operator commands and their results: examine, range, deposit, `R`, `G` / `addrG`, `S`, `L`, and quit. File and quit work stay host services the routine asks for. Apple list, move, verify, and the mini-assembler stay out (`L` remains load).
- Non-GO commands still leave the operator-visible accumulator, flags, program counter, and cycle total unchanged.
- **BREAKING:** `$F000`–`$F7FF` is monitor code, not free RAM. `$0200`–`$02FF` is the line buffer while a line is read. `$27` is the key latch.

## Capabilities

### New Capabilities

- `kernal-keyboard`: `RDKEY` at `$FD0C` returns one host key and clears the latch.

### Modified Capabilities

- `hex-monitor`: Commands run in the resident routine; the line comes from `RDKEY`; output goes through `COUT`.
- `character-memory`: Name `$F000` for the monitor, `$FD0C` for `RDKEY`, `$0200` for the line buffer, and `$27` for the latch.

## Impact

`rom/monitor.asm`, `rom/kernal.asm`, `computer.js`, `monitor.js`, `index.js`, `cpu.js` (optional pause so `RDKEY` can wait without spinning), `docs/memory-map.md`, `README.md`, `AGENTS.md`, ADR 0033 (supersedes the “JavaScript owns parsing” part of ADR 0008). Existing monitor scenarios stay the acceptance check for operator-visible results.
