# 199. A strict check of the specs

Date: 2026-12-28

## Status

Accepted

## Context

`openspec validate --specs --strict` failed 18 of the 91 specs, as 23 requirements were longer than 500 characters. Nothing ran it: the table of the gates ([ADR 0080](0080-path-aware-local-gates.md), [0081](0081-path-aware-ci.md), [0142](0142-rust-is-the-only-host.md)) had no gate for `openspec/`. The long requirements are now split, with the same meaning.

## Decision

- **A fourth gate, `specs`.** `make specs` runs `openspec validate --all --strict`, on the specs and the open changes, so that a long requirement is found before it is archived. The archive is not checked.
- **It runs for files in `openspec/`**, and for those that run everything: the gates, the workflow, the Makefile, and what the table does not know. A change of `crates/` or `Cargo.lock` alone does not run it, so building and changing the code needs no OpenSpec.
- **OpenSpec is pinned** to one version in the Makefile, the workflow and the hook for cloud sessions ([ADR 0058](0058-project-openspec-skills.md)), and a test compares them. If it is missing or of another version, the gate fails and says how to install it. It does not skip, as a skipped gate looks like a passed one.
- **The commit hook calls `make check CHECKS="..."`**, so the gates it chose run at once, whichever they are.
- Rejected: a Rust test that counts characters, which would know one rule and drift from OpenSpec; the check inside `lint`, which would build Rust for a change of prose; and OpenSpec in `mise.toml`, which would make everyone who builds need Node.

## Consequences

- A commit of a file in `openspec/` needs the OpenSpec CLI. The check takes less than a second.
- The ruleset of `main` does not require `specs`. Until its owner adds it, a red `specs` does not block a merge.
- A new version of OpenSpec is a change in three places, and may bring rules that old specs fail.
