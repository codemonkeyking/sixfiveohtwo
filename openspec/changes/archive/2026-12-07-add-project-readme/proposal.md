# Proposal

## Why

The repo has no root `README.md`. `package.json` still describes a file-executing simulator, while the program is a hex monitor over a partial NMOS 6502. A reader should learn what it is, how to run it, and where the code lives without opening ADRs.

## What Changes

- Add a human-readable root `README.md`: purpose, how to run the monitor, a short command list, layout, implemented-vs-missing pointer, and how to test.
- Align `package.json` `description` with that README so npm metadata matches the monitor.
- Do not duplicate the opcode catalog, ADRs, or AGENTS.md. Link to `docs/missing-6502-opcodes.md` and `docs/adr/`.
- No processor or monitor behavior changes.

## Capabilities

### New Capabilities
- `project-readme`: a root README that orients a new reader to the simulator

### Modified Capabilities

## Impact

- New `README.md`
- `package.json` description text
- No `cpu.js`, `cpu/`, `monitor.js`, or test changes
