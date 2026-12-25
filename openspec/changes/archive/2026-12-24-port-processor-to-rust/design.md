# Design

## Context

See proposal.md for why. What shapes the approach:

- `internal/cpu` is 1,141 lines without dependencies. Four function fields on the CPU (`OnStore`, `MapLoad`, `MapStore`, `IRQ`) let `internal/computer` put devices behind memory. Those closures hold the whole computer and change the CPU's cycles, `Halted` and memory while an instruction runs. Rust's borrow rules do not allow that shape.
- The Go functional test takes 0.3 s for 30,646,177 instructions and 96,241,367 cycles. Comparing every instruction is cheap.
- ADR 0042 removed Node because keeping two hosts was costly. Here the overlap is wanted, and it needs an end.
- This Mac has no Rust yet. CI runners have `rustup`.

## Goals / Non-Goals

**Goals:** a port that is shown to be right by comparison and not only by ported tests; an API the devices of the next steps fit into; a rule for the time in which both versions exist.

**Non-Goals:** a faster or restructured processor, a published crate, Rust called from Go, or detailed plans for the later steps.

## Decisions

### 1. Side by side, compared, then removed

Go stays the shipped `go65` until the Rust program passes every feature file. Each step ports a layer with its tests and adds it to the parity check. The last step switches over and deletes Go. Rejected: replacing packages one at a time through cgo, which needs throwaway bindings for every device hook; and a rewrite on a branch, which shows nothing until the end.

A ported package may still change, but in both languages in the same commit. The gate enforces it.

### 2. What "identical" means

| Output | Rule |
| --- | --- |
| Registers, memory, cycles, bus accesses, assembled bytes, text, exit codes | Equal |
| Sound of the voices and of WAV samples | The recorded `.wav` files are equal byte for byte. The synthesizer uses integers only |
| Screenshots | Every decoded pixel and the size are equal. The PNG files may differ, because the two libraries compress differently |
| MP3 sound | Same length, and samples within a tolerance that the sound step sets by measuring. Go itself rounds differently on arm64 and amd64 (ADR 0126) |
| Video | The frames and sound given to ffmpeg follow the rules above. The MP4 is not compared |

Rejected: equal files everywhere, which would mean porting Go's compressor and its floating-point rounding.

### 3. Toolchain and layout

- `mise.toml` pins Rust `1.100.1` (with clippy, rustfmt and llvm-tools) and `cargo-llvm-cov` `0.9.4`. Edition 2024. Rust 1.101.0 is two days old and is left for later.
- A virtual workspace: `Cargo.toml` at the root, crates in `crates/<name>`, `Cargo.lock` committed, `target/` ignored. This crate is `go65-cpu` in `crates/cpu`. Later crates follow the Go packages, so the two can be read side by side.
- `unsafe` is forbidden in the workspace; a crate that needs it (terminal modes) says so itself.
- Coverage counts lines, since stable Rust has no statement count. The floor stays 90%.

### 4. Crates for later steps

Chosen now so that the steps fit together. Each is added, with its own ADR that supersedes the Go one, by the step that uses it.

| Use | Crate | Instead of |
| --- | --- | --- |
| Window | `winit` 0.30 and `softbuffer` 0.4 | Fyne (0047) |
| Sound output | `cpal` 0.18 | oto |
| PNG | `png` 0.18 | `image/png` |
| MP3 | `symphonia` 0.6, MP3 only, or `nanomp3` 0.2; whichever is nearer to ffmpeg on our test files | go-mp3 (0126) |
| Features | `cucumber` 0.23 | Godog (0043) |

winit and softbuffer only put a finished picture on the screen, and the machine already draws one for screenshots. The text window would then show the built-in 8×8 font and not Fyne's, a visible change that the window step must put to the user. Rejected: `eframe`, a whole widget toolkit for one picture; `pixels`, which needs a GPU; `minifb`, with less control of keys.

### 5. The processor and its bus

The Rust processor is two fields: a `Core` (registers, flags, cycles, `halted`, 64 KiB memory) and a `Bus`. The bus is a trait with three methods, each given `&mut Core`: load, store, and whether IRQ is held. The defaults are plain memory and no IRQ. As core and bus are separate fields, a device can change cycles or memory during a store, as in Go, without `unsafe` or `RefCell`.

- `OnStore` needs no fourth method: a bus that wants to know of stores has them all.
- The type is generic over the bus, so plain memory costs no indirect call.
- `ExecuteBytes`, `Disassemble` and similar keep their meaning as `execute_bytes`, `disassemble` and so on. They use raw memory, not the bus, exactly where Go does.
- A stop is an enum, not a string, and prints Go's word.

Go's order is kept because devices can see it: operands load before execution; during it the program counter is still at the instruction, except for jumps, and its base cycles are not yet counted; a page-cross cycle is.

Rejected: `Rc<RefCell<Computer>>` in closures (panics when a device touches the CPU), and returning device effects for later (changes the order).

### 6. Opcode table

One `const` table of 256 optional rows, built from the family modules (`registers`, `flags`, `branches`, `math`, `control`). Go's `Register` in `init` has no Rust counterpart; a duplicate opcode is a compile error instead of a panic at start. Addressing modes are an enum.

### 7. The parity check

Two small programs with the same output format: `internal/parity/cputrace` in Go and an example `cputrace` in `crates/cpu`. The Go one is outside `internal/cpu`, whose coverage floor counts every package below it. Each makes its cases from the same seeded generator (splitmix64), so no case file is stored:

1. Every opcode byte with 2,000 random states, one instruction from memory, half on a recording bus.
2. Random byte streams through `ExecuteBytes`, incomplete ones included.
3. Random programs run with each stop option and an IRQ from a random cycle.
4. Listings, state lines and hex parsing of random and hand-picked input.
5. The functional test, one instruction at a time.

They print a digest for each block of cases, and for each 65,536 instructions of the functional test. A script runs both at once and compares. On a difference it asks both for that block in full and prints the first case that differs. Hand-written cases for known corners (decimal mode, `JMP ($xxFF)`, zero-page and PC wrap) come first, so random states are not the only guard.

`make parity` skips part 5 with a message when the functional ROM is not there; `make rust-functional` fetches it and requires it, and CI runs that. The aim is under a minute for the whole `rust` gate with a warm build, its independent parts running at the same time.

Rejected: recorded expected results, which go stale and are large; and ported tests alone, which would repeat any mistake in reading the Go code.

### 8. The gate

A fourth gate, `rust`, beside `test`, `lint` and `bdd`. `crates/`, `Cargo.toml` and `Cargo.lock` select only it, since nothing in Go reads them. `internal/cpu/` and `internal/parity/` select all four. `mise.toml`, `Makefile` and unknown files select all four, as they select everything today. The CI job needs Go for the parity check, but no Fyne headers, because `internal/cpu` does not link the window.

### 9. Order of the later steps

By what imports what:

1. `assemble`, `load`, `text`, `video`, `clock`, `display` without the window.
2. `sound`, with the MP3 decoder, but no speaker.
3. `computer` with its devices, the ROM sources, and `keyboard`.
4. `osfs`, `tty`, `monitor`, `cc`.
5. The headless program: options, screenshots, `-wav` and `-video`. From here whole runs of the examples are compared.
6. The window and the speaker.
7. The feature files and c-testsuite on a Rust runner.
8. Switch `go65` to Rust and remove Go, its gates and its pins.

ROM-only work (backlog item 2, in part) can go on at any time. Host features (items 3 to 5) wait for the step that ports their package, or are written twice.

## Risks / Trade-offs

- [The port stalls and two hosts stay, as ADR 0042 warned] → Go stays complete, so stopping costs only the Rust crates; ADR 0133 says to finish or remove them.
- [Both sides share a mistake in the generator or comparison] → the check is tried against a deliberate fault, and the ported tests and functional test do not depend on it.
- [The bus does not fit a device in step 3] → the tests here include a device that changes cycles, sets `halted`, writes memory in a store and holds IRQ, which is all that the timer, memory manager and sound do to the CPU today.
- [Commits to `internal/cpu` take longer] → only those run all four gates.
- [Rust is a new download for contributors] → `mise install` fetches it, and only the `rust` gate needs it.

## Migration Plan

Nothing is deployed. To undo this change, remove `crates/`, the Cargo files, `cputrace`, the gate and the pins.
