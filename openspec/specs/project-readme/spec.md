# project-readme Specification

## Purpose

A new reader can learn what sixtyfiveohtwo is, how to start the monitor, and where to look next without reading the source first.

## Requirements

### Requirement: Root README orients a reader
The repository MUST include a root `README.md` that states the project is a MOS NMOS 6502 simulator with an Apple IIe–style hex monitor, how to run it with the pinned Node toolchain, the monitor prompt and main commands (examine, deposit, registers, GO, save, load, quit), the public layout (`index.js`, `monitor.js`, `cpu.js` plus `cpu/` instruction modules), that opcode coverage is partial and catalogued in `docs/missing-6502-opcodes.md`, and how to run unit and BDD tests. It MUST NOT paste the full opcode catalog or the ADR bodies.

#### Scenario: A reader opens the repository
- **WHEN** someone opens the project root
- **THEN** `README.md` describes the simulator, how to start it, and links to the missing-opcode catalog

#### Scenario: Package description matches the README
- **WHEN** a reader checks `package.json` `description`
- **THEN** it agrees with the README that the program is a hex-monitor 6502 simulator, not a file-only executor
