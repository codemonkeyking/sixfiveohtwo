# Spec Delta

## MODIFIED Requirements

### Requirement: README names the simulator and how to run it
The repository MUST include a root `README.md` that states the project is a MOS NMOS 6502 simulator with an Apple IIe–style hex monitor, and MUST say how to run it with the pinned Rust toolchain. It MUST state that `six` with no files starts the machine at the resident monitor, not a host REPL. It MUST document `six -h` (or `-help`) and that `six` assembles and runs one or more `.asm` files then exits. It MUST name `six` with `examples/ttt.asm`.

#### Scenario: A reader opens the repository
- **WHEN** someone opens the project root
- **THEN** `README.md` describes the simulator and how to start it with Cargo

#### Scenario: Assembly files
- **WHEN** a reader looks for how to run a host assembly file
- **THEN** the README shows `six` with an `.asm` path such as `examples/hello-world.asm`
- **AND** the README names `-h` or `-help`

#### Scenario: Tic-tac-toe via `six`
- **WHEN** a reader looks for how to run tic-tac-toe
- **THEN** the README shows `six` with `examples/ttt.asm`

### Requirement: README describes public layout
The README MUST name the crates `six` as the launch, `monitor` as the host adapter, `cpu` with its opcode family modules, `computer`, `text`, `display` and `assemble`.

#### Scenario: Layout
- **WHEN** a reader looks for where code lives
- **THEN** the README names the launch, monitor adapter, processor, instruction modules, text-page helpers, display formatter, and assembler
