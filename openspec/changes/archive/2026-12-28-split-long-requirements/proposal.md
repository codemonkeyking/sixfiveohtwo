# Proposal

## Why

`openspec validate --specs --strict` fails 18 of the 91 specs, because 23 requirements are longer than 500 characters. Such a requirement states several behaviors at once, so it is hard to see which of them a scenario covers. Nothing runs this check, so new ones appear unseen.

## What Changes

- Each of the 23 requirements keeps its name, its scenarios and its main behavior. What else it stated moves into 34 new requirements with a scenario each.
- The behavior of the machine and its programs does not change, and no statement is lost.
- A new gate, `make specs`, runs the strict check on all specs and open changes. The commit hook and the pull request run it when a file in `openspec/` changes, and `make check` always does.

Out of scope: statements that are out of date (see the design), requirements under the limit, and archived changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `kernal-text`: three requirements are split
- `os-filesystem`, `os-shell`, `three-body-orbits`: two each
- `aux-banks`, `bin-tools`, `cc-driver`, `character-memory`, `christmas-demo`, `firmware-rom`, `headless-run`, `hex-monitor`, `memory-manager`, `native-assembler`, `processor-modules`, `railroad-game`, `serial-port`, `text-display`: one each
- `pull-request-checks`: a fourth check, `specs`, which files need it, and what it accepts

## Impact

- `openspec/specs/`: 19 specs
- `scripts/gates.sh`, `Makefile`, `.github/workflows/pull-request-checks.yml`, `crates/testroot/tests/gates.rs`
- ADR 0199, `AGENTS.md`, `README.md`, `docs/testing.md`, and the slides `glance` and `next`
- A commit that changes `openspec/` needs the pinned OpenSpec CLI on the machine. No crate, ROM or example changes.
