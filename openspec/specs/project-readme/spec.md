# project-readme Specification

## Purpose

A new reader can learn what sixtyfiveohtwo is, how to start the monitor, and where to look next without reading the source first.

## Requirements

### Requirement: README names the simulator and how to run it
The repository MUST include a root `README.md` that states the project is a MOS NMOS 6502 simulator with an Apple IIe–style hex monitor, and MUST say how to run it with the pinned Node toolchain and the pinned Go toolchain. It MUST state that `node index.js` starts the machine at the resident monitor, not a JavaScript REPL, and that `go65` does the same.

#### Scenario: A reader opens the repository
- **WHEN** someone opens the project root
- **THEN** `README.md` describes the simulator and how to start it with Node and with Go

### Requirement: README lists monitor commands
The README MUST name the monitor prompt and the main commands: examine, deposit, assemble, registers, GO, save, load, disassemble, and quit. It MUST say that a successful assemble stays in line-entry at the next address until an empty line.

#### Scenario: Command list
- **WHEN** a reader looks for how to use the `*` prompt
- **THEN** the README lists examine, deposit, assemble, registers, GO, save, load, disassemble, and quit
- **AND** the README says assemble continues at the next address

### Requirement: README describes public layout
The README MUST name `index.js` as the Node process that creates the computer and launches `$F000`, `monitor.js` as the host adapter, `cpu.js`, the `cpu/` instruction modules, `text.js`, `display.js`, and the assembler as the Node layout. It MUST name `cmd/go65` as the Go launch, the Go processor package, and that Node remains until the Go host replaces it.

#### Scenario: Layout
- **WHEN** a reader looks for where code lives
- **THEN** the README names the Node launch, monitor, processor, instruction modules, text-page helpers, display formatter, and assembler
- **AND** the README names `cmd/go65` and the Go processor package

### Requirement: README states NMOS opcode coverage
The README MUST state that legal documented NMOS opcodes are implemented, and that the simulator is not a 65C02 and does not execute undocumented encodings. It MUST NOT paste the full opcode catalog or the ADR bodies.

#### Scenario: Coverage statement
- **WHEN** a reader wants to know which opcodes run
- **THEN** the README says the legal NMOS set is implemented without embedding that catalog

### Requirement: README says how to test
The README MUST say how to run Node unit tests, Node BDD tests, and Go unit tests.

#### Scenario: Test commands
- **WHEN** a reader wants to run checks
- **THEN** the README names `npm test` and `npm run test:bdd`
- **AND** the README names the Go test command

### Requirement: README names the text page
The README MUST state that an 80×24 packed glyph-and-color page occupies `$0400`–`$12FF` and MUST name `text.js` as the host helpers for that page.

#### Scenario: Text page in the README
- **WHEN** a reader looks for where screen memory lives
- **THEN** the README names `$0400`–`$12FF` and `text.js`

### Requirement: README names the display and Lorem example
The README MUST name `display.js` as the terminal formatter for the text page and MUST name `examples/lorem.js` as a colored Lorem Ipsum sample.

#### Scenario: Display and example in the README
- **WHEN** a reader looks for how to see the text page
- **THEN** the README names `display.js` and `examples/lorem.js`

### Requirement: README or docs show the memory map
The project MUST document the 64KiB layout, glyphs `$0400`–`$0B7F`, color indices `$D800`–`$DF7F`, and the RGBA table `$E000`–`$E03F`.

#### Scenario: Memory map is documented
- **WHEN** a reader looks for where RAM regions live
- **THEN** `docs/memory-map.md` names `$0400`–`$0B7F`, `$D800`–`$DF7F`, and `$E000`

### Requirement: README names the assembler and kernal
The README MUST name the host assembler, kernal text source, and `examples/lorem.asm`. It MUST name SETCOL, GETCOL, SETPAL, GETPAL, and RND with their JSR addresses. It MUST name `examples/ttt.asm`.

#### Scenario: Assembler in the README
- **WHEN** a reader looks for how to assemble a program
- **THEN** the README names the assembler and `examples/lorem.asm`

#### Scenario: Color kernal in the README
- **WHEN** a reader looks for kernal text I/O
- **THEN** the README names SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, and GETPAL `$FFE1`

#### Scenario: RND and tic-tac-toe in the README
- **WHEN** a reader looks for RND or the game example
- **THEN** the README names RND `$FFE4` and `examples/ttt.asm`

### Requirement: Package description matches the README
`package.json` `description` MUST agree with the README that the program is a hex-monitor 6502 simulator, not a file-only executor.

#### Scenario: npm description
- **WHEN** a reader checks `package.json` `description`
- **THEN** it describes a hex-monitor 6502 simulator
