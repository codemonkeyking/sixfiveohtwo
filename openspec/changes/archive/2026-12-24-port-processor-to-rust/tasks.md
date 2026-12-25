# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 6 only.

## 1. Decisions and toolchain

- [x] 1.1 Write ADR 0133 (side by side until the end, what identical means, pins and layout, crates for later steps, order of the steps) from design decisions 1 to 4 and 9. Mark ADR 0042 superseded by it; leave 0043, 0047 and 0126 accepted, since Go still uses those modules. List it in `docs/adr/README.md` and `AGENTS.md`. The links resolve.
- [x] 1.2 Pin Rust 1.100.1 with clippy, rustfmt and llvm-tools, and `cargo-llvm-cov` 0.9.4 (`aqua:taiki-e/cargo-llvm-cov`), in `mise.toml`. After `mise install`, `mise exec -- cargo --version`, `cargo clippy --version` and `cargo llvm-cov --version` show them.
- [x] 1.3 Add the workspace `Cargo.toml` (edition 2024, `unsafe` forbidden), an empty `crates/cpu`, `Cargo.lock`, and `target/` in `.gitignore`. `cargo test --workspace` passes, `cargo tree` shows no dependency, and `gofmt -l .` and `go vet ./...` still pass.

## 2. Processor core

- [x] 2.1 Port the tests for a new processor, load, store and bus; then write `Core`, `Bus` and the generic processor. Include a test device that, in a store, changes the cycle total, sets `halted` and writes memory, and that holds IRQ. The tests pass.
- [x] 2.2 Port the tests of decoding and `execute_bytes` (unknown and incomplete opcodes leave everything unchanged, error texts, wrap at `$FFFF`); then write the row type, the table and `execute_bytes`. The tests pass.
- [x] 2.3 Write ADR 0134 (core and bus, order of effects a device can see, stops as an enum, `const` table) and list it as in 1.1. The links resolve.

## 3. Instructions

- [x] 3.1 Port the tests and rows of `registers` and `flags`. Their tests pass.
- [x] 3.2 Port the tests and rows of `math`, with NMOS decimal mode and read-modify-write. `decimal_test.go`'s cases pass in Rust.
- [x] 3.3 Port the tests and rows of `branches` and `control`, with `JMP ($xxFF)`, stack wrap and hardware BRK. Their tests pass.
- [x] 3.4 Port the frozen legal set and the masswerk cycle table with its page-cross and branch cases. 151 opcodes execute with those cycles, and the other 105 are refused.
- [x] 3.5 Port the tests of runs from memory (return, BRK, unknown, break, pause, halt, slice, limit, IRQ masked and taken); then write `run_from_memory` and `call_from_memory`. The tests pass.
- [x] 3.6 Port the tests of `format_state`, `disassemble` and `parse_hex_bytes`; then write them. The tests pass.
- [x] 3.7 Port the functional test; it reads the ROM where Go does and honors `FUNCTIONAL_TEST_BIN` and `FUNCTIONAL_TEST_REQUIRED`. In a release build it reaches `$3469` after 30,646,177 instructions and 96,241,367 cycles.

## 4. Parity check

- [x] 4.1 Test the splitmix64 generator and the digest against the same fixed values in both languages; then write them in `internal/parity/cputrace` and the `cputrace` example. Both tests pass.
- [x] 4.2 Write the five parts of design decision 7 in both programs, hand-written corner cases first, with an option that prints one block in full. Run by hand, both print the same.
- [x] 4.3 Write the script that runs both at once, compares, and reports the first difference; test it with stand-in programs that agree, differ in one case, end early, and fail to start. Add `make parity`. The script's tests pass, and `make parity` finds no difference.
- [x] 4.4 Break the Rust processor in three ways, one at a time and not committed: V in decimal SBC, a missing page-cross cycle, and the two pushes of `JSR` swapped. `make parity` fails each time and names a case that shows it. Restore the code; it passes.
- [x] 4.5 Compare the time of the functional test in both. If Rust's release build is slower than Go, find out why, and record both times in ADR 0134.

## 5. Gate and CI

- [x] 5.1 Change the cases in `scripts/gates_test.go`: `crates/` and the Cargo files give `rust`; `internal/cpu/` and `internal/parity/` give all four; other Go files give the three as before; `mise.toml`, `Makefile`, workflow, scripts, unknown and empty give all four; 6502 files and docs are unchanged. Then change `scripts/gates.sh`. `go test ./scripts` passes.
- [x] 5.2 Add `make rust` (format check, clippy with warnings as errors, tests with 90% line coverage, parity; parts that do not depend on each other at the same time) and `make rust-functional`. Both pass, `make rust` fails for an unformatted file and for a clippy warning, and with a warm build it takes under a minute.
- [x] 5.3 Add the `rust` job to the workflow, with its output from `changes`, Go and Rust at the pinned versions, its own cache, `make rust` and `make rust-functional`. On the pull request the job runs and passes.
- [x] 5.4 Update `AGENTS.md` (Rust section: toolchain, layout, `make rust`; a ported package changes in both languages in one commit) and `README.md` (Rust in the setup and test sections). The commands in them run as written.
- [x] 5.5 Update the deck slides `glance` (ADR count and text), `arch` and `next` (the port to Rust has begun, processor first), and republish those files. The live artifact shows them.

## 6. Integration

- [x] 6.1 Run `make test`, `make lint`, `make bdd`, `make rust` and `make rust-functional`; all pass.
- [x] 6.2 Check that `git diff main -- cmd internal rom` shows only `internal/parity/cputrace` added, and that `go65 -h` prints what it printed before.
