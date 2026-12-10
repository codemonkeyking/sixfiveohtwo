# Spec Delta

## MODIFIED Requirements

### Requirement: README names the simulator and how to run it
The repository MUST include a root `README.md` that states the project is a MOS NMOS 6502 simulator with an Apple IIe–style hex monitor, and MUST say how to run it with the pinned Go toolchain. It MUST state that `go65` with no files starts the machine at the resident monitor, not a host REPL. It MUST document `go65 -h` (or `-help`) and that `go65` assembles and runs one or more `.asm` files then exits. It MUST name `go65` with `examples/ttt.asm`. It MUST NOT tell the reader to `go run ./examples`.

#### Scenario: A reader opens the repository
- **WHEN** someone opens the project root
- **THEN** `README.md` describes the simulator and how to start it with Go

#### Scenario: Assembly files
- **WHEN** a reader looks for how to run a host assembly file
- **THEN** the README shows `go65` with an `.asm` path such as `examples/hello.asm`
- **AND** the README names `-h` or `-help`

#### Scenario: Tic-tac-toe via go65
- **WHEN** a reader looks for how to run tic-tac-toe
- **THEN** the README shows `go65` with `examples/ttt.asm`
- **AND** it does not show `go run ./examples`
