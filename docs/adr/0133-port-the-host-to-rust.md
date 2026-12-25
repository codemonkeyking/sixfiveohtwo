# 133. Port the host to Rust, side by side with Go

Date: 2026-12-24

## Status

Accepted. Supersedes ADR 0042.

## Context

All host code is Go: about 10,000 lines in `cmd/` and `internal/`, and 27,000 lines of tests. It is to become Rust. That is too much for one change, and the simulator has to work after every step. ADR 0042 removed Node because keeping two hosts was costly, so this time the overlap needs rules and an end.

## Decision

- **Go stays the shipped `go65` until Rust does everything it does.** Each step ports a layer with its tests and adds it to a parity check, which gives both versions the same inputs and fails on the first difference. The last step switches over and removes Go. Rejected: replacing packages one at a time through cgo, which needs throwaway bindings for every device hook; and a rewrite on a branch, which shows nothing until the end.
- **A ported package changes in both languages in the same commit.** The `rust` gate enforces it.
- **What "identical" means:**

  | Output | Rule |
  | --- | --- |
  | Registers, memory, cycles, bus accesses, assembled bytes, text, exit codes | Equal |
  | Sound of the voices and of WAV samples | The recorded `.wav` files are equal byte for byte; the synthesizer uses integers only |
  | Screenshots | The size and every decoded pixel are equal; the PNG files may differ, because the libraries compress differently |
  | MP3 sound | Same length, and samples within a tolerance that the sound step sets by measuring; Go itself rounds differently on arm64 and amd64 ([ADR 0126](0126-play-mp3-files.md)) |
  | Video | The frames and sound given to ffmpeg follow the rules above; the MP4 is not compared |

  Rejected: equal files everywhere, which would mean porting Go's compressor and its floating-point rounding.
- **`mise.toml` pins Rust `1.100.1`** with clippy, rustfmt and llvm-tools, and `cargo-llvm-cov` `0.9.4`. A newer version needs an ADR. Go stays pinned at `1.27.5` until it is removed.
- **A Cargo workspace at the root, one crate in `crates/` for each ported package**, edition 2024, `Cargo.lock` committed, `unsafe` forbidden unless a crate says why.
- **`make rust` is a fourth gate** beside `test`, `lint` and `bdd`: format, clippy with warnings as errors, tests with 90% of lines covered (stable Rust does not count statements), and parity. The table of [ADR 0080](0080-path-aware-local-gates.md) and [0081](0081-path-aware-ci.md) gains it: Rust files select only it, and a Go package with a Rust version selects all four.
- **Crates for later steps**, each added by the step that uses it, with an ADR that supersedes the Go choice: `winit` and `softbuffer` for the window ([ADR 0047](0047-fyne-text-window.md)), `cpal` for sound, `png`, `symphonia` or `nanomp3` for MP3 (whichever is nearer to ffmpeg on the test files), and `cucumber` for the features ([ADR 0043](0043-godog-features.md)). Rejected: `eframe`, a widget toolkit to show one picture; `pixels`, which needs a GPU; `minifb`, with less control of keys.
- **Order**, by what imports what: (1) processor; (2) `assemble`, `load`, `text`, `video`, `clock`, `display`; (3) `sound`; (4) `computer`, ROM sources, `keyboard`; (5) `osfs`, `tty`, `monitor`, `cc`; (6) the headless program; (7) window and speaker; (8) features and c-testsuite; (9) switch, and remove Go.

## Consequences

- Until step 9 contributors need both toolchains; `mise install` gets them.
- Host features wait for the step that ports their package, or are written twice.
- If the port stalls, nothing is lost but the crates, since Go is complete. Then finish it or remove them; do not keep two hosts.
- The text window would show the built-in 8×8 font instead of Fyne's. Step 7 has to settle that.
- 6502 and C code are not affected.
