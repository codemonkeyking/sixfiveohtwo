# Tasks

Write each task's test first and see it fail for the expected reason. Run the full gates in group 4 only.

## 1. Recorder

- [x] 1.1 Port the tests of `internal/movie` with a script as ffmpeg; then `crates/movie`. They pass, the one with the real ffmpeg included.

## 2. Program

- [x] 2.1 Port the tests of the options; then `Launch::parse`. They pass.
- [x] 2.2 Port the tests of file runs and sessions, screenshots, `-wav`, `-video` and pacing, but not those of a window; then `Launch::run`. They pass.
- [x] 2.3 Write tests that start the program: SIGINT during a shell program and at the prompt, and a closed output; then the hooks and `main.rs`. They pass.
- [x] 2.4 Write ADR 0139 (parity by whole runs, `png`, `signal-hook`) and list it in `docs/adr/README.md` and `AGENTS.md`. The links resolve.

## 3. Parity, gates and docs

- [x] 3.1 Write `internal/parity/runs` and add it to `make parity`. It agrees, and fails with a named run for each of: a frame that is late, a screenshot without the division by alpha, and an error text without its option.
- [x] 3.2 Change `scripts/gates_test.go` for the ported packages; then `scripts/gates.sh`, and the `rust` job. `go test ./scripts` passes.
- [x] 3.3 Update `AGENTS.md`, `README.md` and `docs/backlog.md`, and the deck slides `glance`, `arch` and `next`, and republish those. The live artifact shows them.

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, `make bdd` and `make rust`; all pass.
