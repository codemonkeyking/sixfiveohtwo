# project-readme Specification

## Purpose

A new reader can learn what sixtyfiveohtwo is, how to start the monitor, and where to look next without reading the source first.

## Requirements

### Requirement: README names the simulator and how to run it
The repository MUST include a root `README.md` that states the project is a MOS NMOS 6502 simulator with an Apple IIe–style hex monitor, and MUST say how to run it with the pinned Node toolchain.

#### Scenario: A reader opens the repository
- **WHEN** someone opens the project root
- **THEN** `README.md` describes the simulator and how to start it

### Requirement: README lists monitor commands
The README MUST name the monitor prompt and the main commands: examine, deposit, registers, GO, save, load, and quit.

#### Scenario: Command list
- **WHEN** a reader looks for how to use the `*` prompt
- **THEN** the README lists examine, deposit, registers, GO, save, load, and quit

### Requirement: README describes public layout
The README MUST name `index.js`, `monitor.js`, `cpu.js`, the `cpu/` instruction modules, and `text.js` as the public layout.

#### Scenario: Layout
- **WHEN** a reader looks for where code lives
- **THEN** the README names the session, monitor, processor entry, instruction modules, and text-page helpers

### Requirement: README points at opcode coverage without copying it
The README MUST state that opcode coverage is partial and MUST point at `docs/missing-6502-opcodes.md`. It MUST NOT paste the full opcode catalog or the ADR bodies.

#### Scenario: Catalog link
- **WHEN** a reader wants the implemented versus missing opcode list
- **THEN** the README links to `docs/missing-6502-opcodes.md` instead of embedding that catalog

### Requirement: README says how to test
The README MUST say how to run unit tests and BDD tests.

#### Scenario: Test commands
- **WHEN** a reader wants to run checks
- **THEN** the README names `npm test` and `npm run test:bdd`

### Requirement: README names the text page
The README MUST state that an 80×24 packed glyph-and-color page occupies `$0400`–`$12FF` and MUST name `text.js` as the host helpers for that page.

#### Scenario: Text page in the README
- **WHEN** a reader looks for where screen memory lives
- **THEN** the README names `$0400`–`$12FF` and `text.js`

### Requirement: Package description matches the README
`package.json` `description` MUST agree with the README that the program is a hex-monitor 6502 simulator, not a file-only executor.

#### Scenario: npm description
- **WHEN** a reader checks `package.json` `description`
- **THEN** it describes a hex-monitor 6502 simulator
