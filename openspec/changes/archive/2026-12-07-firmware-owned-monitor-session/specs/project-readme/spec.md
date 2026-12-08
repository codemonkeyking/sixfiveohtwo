# Spec Delta

## MODIFIED Requirements

### Requirement: README names the simulator and how to run it
The repository MUST include a root `README.md` that states the project is a MOS NMOS 6502 simulator with an Apple IIe–style hex monitor, and MUST say how to run it with the pinned Node toolchain. It MUST state that `node index.js` starts the machine at the resident monitor, not a JavaScript REPL.

#### Scenario: A reader opens the repository
- **WHEN** someone opens the project root
- **THEN** `README.md` describes the simulator and how to start it

### Requirement: README describes public layout
The README MUST name `index.js` as the process that creates the computer and launches `$F000`, `monitor.js` as the host adapter, `cpu.js`, the `cpu/` instruction modules, `text.js`, `display.js`, and the assembler as the public layout.

#### Scenario: Layout
- **WHEN** a reader looks for where code lives
- **THEN** the README names the launch, monitor, processor, instruction modules, text-page helpers, display formatter, and assembler
