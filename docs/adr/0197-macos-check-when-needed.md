# 197. The check on macOS runs when a change can matter to it

Date: 2026-12-28

## Status

Accepted. Supersedes when `macos` runs in ADR 0163.

## Context

The job `macos` ([ADR 0163](0163-macos-in-ci.md)) ran whenever `lint` did, so for every change of Rust. GitHub has too few macOS runners: a job waits, is canceled after 15 minutes, and starts again ([ADR 0184](0184-start-jobs-without-a-runner-again.md)). Pull request 143, a game in C and assembly, waited like this, although little of it could break on macOS only.

## Decision

- **`scripts/gates.sh --macos` answers `true` or `false`** for the changed files, beside `--classify`. It is not a fourth gate, as the hook on the owner's Mac has nothing more to run for it.
- **`true` is for what macOS builds or runs differently**: the crates `window`, `sound`, `speaker`, `tty`, `bundle` and `six`, each `Cargo.toml` and the lock file, the scripts, the Makefile and the workflow, and any file the table does not know. The other crates, the ROM, the examples, the features and prose are `false`, and so are `NOTICE` and `LICENSE`, which the app only copies.
- **A push to `main` always runs it**, as does a list of files that cannot be read.
- **A test looks for `target_os = "macos"`** in the sources, so that a crate that gets such code must get into the table.
- Rejected: no check on macOS at all, as a commit from Linux, such as one of a cloud session, would never be built there; and clippy for macOS on Linux, which does not build the app.

## Consequences

- Most pull requests do not wait for a macOS runner.
- A change of another crate or of an example that breaks only the app shows on `main`, after the merge.
- The job may still wait on `main`, where it holds up nobody, and ADR 0184 still applies.
