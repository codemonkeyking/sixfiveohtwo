## Why

The 90% statement gate in `make test` counts statements, not behavior, so untested branches, missing edge cases, and code that drifted from its spec or ADR can hide behind a passing run. A full read of the repository finds them and ranks them.

## What Changes

- Read every package under `internal/` and `cmd/go65`, the ROM sources (`rom/*.asm`), `examples/`, `features/`, and the `*_test.go` files.
- Write `docs/review/repository-review.md`: a ranked list of defects and gaps, each with a file and line, the evidence, and a suggested fix.
- Add a failing Go test for each defect that a test can show, kept in a skipped state with a reference to its finding so `make test` stays green.
- No production code changes. Fixes are separate changes proposed from the findings.

## Capabilities

### New Capabilities
- `repository-review`: the review report and its required coverage of the codebase.

### Modified Capabilities
- None.

## Impact

- New `docs/review/repository-review.md`; new `*_test.go` cases next to the packages they cover.
- A short ADR is not needed (no runtime, memory, or CPU API decision). Deck `next` gets one line about the review and its findings.
