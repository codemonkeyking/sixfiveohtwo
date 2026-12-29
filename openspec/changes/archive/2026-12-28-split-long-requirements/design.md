# Design

## Context

See proposal.md for why. `scripts/gates.sh` chooses the gates for the commit hook and for the pull request (ADR 0080, 0081, 0142), and `crates/testroot/tests/gates.rs` pins its table. Files in `openspec/` need no gate now. The OpenSpec CLI is pinned to 2.3.0 in `.claude/hooks/install-openspec.sh`, for cloud sessions only (ADR 0058). The strict check of everything takes about 0.2 seconds.

## Goals / Non-Goals

**Goals:** every spec passes the strict check, with the same meaning, and stays so.

**Non-Goals:** correcting statements that are out of date. The split keeps them, so that a reader can compare old and new. Seen on the way: `aux-banks` does not name all parts of the text bank that the shell has now, a scenario of `character-memory` has `$0C00` in its name, and `pull-request-checks` says that `macos` runs whenever `lint` does, which ADR 0197 changed.

## Decisions

- **MODIFIED plus ADDED, not REMOVED.** A long requirement keeps its name and all its scenarios, so links and history hold. What moves out is an ADDED requirement with a new scenario that shows an existing statement. A scenario may therefore stay with the old name although its statement moved.
- **The real check, not one of our own.** A Rust test of the 500 characters would need no tool, but would know one rule and drift from OpenSpec. `make specs` runs `openspec validate --all --strict`. `--all` includes open changes, so a long requirement is found before it is archived.
- **A gate of its own, `specs`.** As part of `lint` it would be required at once, but every change of a spec would build Rust. The table gets `openspec/*` for `specs` only, and names `crates/*`, `Cargo.toml` and `Cargo.lock` for the other three, so that a commit of code does not need OpenSpec. What the table does not know runs all four. The table for macOS stays as it is.
- **The hook calls `make check CHECKS="$gates"`.** `check` runs the parts of `CHECKS`, which is all four by default. So the three gates of a code change still run at once.
- **The version stays in one form.** `make specs` compares `openspec --version` with its pin and, if it differs or is missing, fails with the `npm install -g` line. It does not skip, as a skipped gate looks like a passed one. A test holds the pins of the Makefile, the hook of the cloud sessions and the workflow equal. `mise.toml` does not get it, because that would make Node a need of everyone who builds.
- **The workflow** gets a job `specs` that installs the CLI with npm, which the runner has, and runs `make specs`. It needs no Rust.
- **ADR 0199** records the gate, and changes the status of no other record.

## Risks / Trade-offs

- [The ruleset of `main` does not require `specs`, so a red one does not block] → Its owner may add it. An agent does not change the ruleset.
- [The gate fails until the main specs are split] → The specs are synced in the first group of tasks, and all goes in one commit.
- [A meaning changes by accident] → Task 1.2 compares each old text with its parts.
- [The specs are synced before the archive] → Archive with `--skip-specs`, or the additions would be refused as duplicates.
