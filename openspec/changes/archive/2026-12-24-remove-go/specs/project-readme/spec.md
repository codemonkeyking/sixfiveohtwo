# Spec Delta

## MODIFIED Requirements

### Requirement: README names the simulator and how to run it
The repository MUST include a root `README.md` that states the project is a MOS NMOS 6502 simulator with an Apple IIe–style hex monitor, and MUST say how to run it with the pinned Rust toolchain. It MUST state that `go65` with no files starts the machine at the resident monitor, not a host REPL. It MUST document `go65 -h` (or `-help`) and that `go65` assembles and runs one or more `.asm` files then exits. It MUST name `go65` with `examples/ttt.asm`.

#### Scenario: A reader opens the repository
- **WHEN** someone opens the project root
- **THEN** `README.md` describes the simulator and how to start it with Cargo

#### Scenario: Assembly files
- **WHEN** a reader looks for how to run a host assembly file
- **THEN** the README shows `go65` with an `.asm` path such as `examples/hello-world.asm`
- **AND** the README names `-h` or `-help`

#### Scenario: Tic-tac-toe via go65
- **WHEN** a reader looks for how to run tic-tac-toe
- **THEN** the README shows `go65` with `examples/ttt.asm`

### Requirement: README describes public layout
The README MUST name the crates `go65` as the launch, `monitor` as the host adapter, `cpu` with its opcode family modules, `computer`, `text`, `display` and `assemble`.

#### Scenario: Layout
- **WHEN** a reader looks for where code lives
- **THEN** the README names the launch, monitor adapter, processor, instruction modules, text-page helpers, display formatter, and assembler

### Requirement: README says how to test
The README MUST say how to run the tests.

#### Scenario: Test commands
- **WHEN** a reader wants to run checks
- **THEN** the README names `make test` and `make check`

### Requirement: README says how to run Gherkin
The README MUST name `make bdd` and MUST name `features/` as the Gherkin directory.

#### Scenario: BDD command
- **WHEN** a reader wants to run behavior scenarios
- **THEN** the README names `make bdd` and `features/`

### Requirement: README names the text page
The README MUST state that an 80×24 packed glyph-and-color page occupies text bank `$0400`–`$12FF` (aux bank 1) and MUST name `crates/text` as the host helpers for that page.

#### Scenario: Text page in the README
- **WHEN** a reader looks for where screen memory lives
- **THEN** the README names text bank `$0400`–`$12FF` and `crates/text`

### Requirement: README names the display and Lorem example
The README MUST name `crates/display` as the host display for the text page, MUST name the text window as how operators see colored glyph RAM and type keys for RDKEY, and MUST name `examples/lorem.asm` as a colored Lorem Ipsum sample.

#### Scenario: Display and example in the README
- **WHEN** a reader looks for how to see the text page
- **THEN** the README names `crates/display`, the text window, window keys, and `examples/lorem.asm`
