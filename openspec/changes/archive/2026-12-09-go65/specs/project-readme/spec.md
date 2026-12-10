# Spec Delta

## MODIFIED Requirements

### Requirement: README names the simulator and how to run it
The repository MUST include a root `README.md` that states the project is a MOS NMOS 6502 simulator with an Apple IIe–style hex monitor, and MUST say how to run it with the pinned Node toolchain and the pinned Go toolchain. It MUST state that `node index.js` starts the machine at the resident monitor, not a JavaScript REPL, and that `go65` does the same.

#### Scenario: A reader opens the repository
- **WHEN** someone opens the project root
- **THEN** `README.md` describes the simulator and how to start it with Node and with Go

### Requirement: README describes public layout
The README MUST name `index.js` as the Node process that creates the computer and launches `$F000`, `monitor.js` as the host adapter, `cpu.js`, the `cpu/` instruction modules, `text.js`, `display.js`, and the assembler as the Node layout. It MUST name `cmd/go65` as the Go launch, the Go processor package, and that Node remains until the Go host replaces it.

#### Scenario: Layout
- **WHEN** a reader looks for where code lives
- **THEN** the README names the Node launch, monitor, processor, instruction modules, text-page helpers, display formatter, and assembler
- **AND** the README names `cmd/go65` and the Go processor package

### Requirement: README says how to test
The README MUST say how to run Node unit tests, Node BDD tests, and Go unit tests.

#### Scenario: Test commands
- **WHEN** a reader wants to run checks
- **THEN** the README names `npm test` and `npm run test:bdd`
- **AND** the README names the Go test command
