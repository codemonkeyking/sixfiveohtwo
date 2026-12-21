# Proposal

## Why

`make test`, `make lint`, and `make bdd` take minutes (the features package alone ~330 s in one run). Every scenario in the BDD suite creates a fresh `computer.New()` that assembles ~5 400 lines of ROM source four times (kernal, monitor, shell, monext). The 13 unit-test packages in `make test` run sequentially with individual coverage profiles. These costs multiply across the pre-commit hook and CI, slowing local iteration and pull-request feedback.

## What Changes

- **Measure**: profile where wall-clock time goes per package, scenario, and gate so decisions are data-driven.
- **Cache assembled ROM**: `computer.New()` re-assembles four ROM sources on every call. Cache the assembled memory image (a snapshot of the CPU memory after assembly) so it is built once and copied on each `New()`.
- **Parallel unit-test packages**: run the 13 `make test` package specs concurrently instead of sequentially, merging coverage profiles afterward.
- **Parallel Godog**: `make bdd` runs the scenarios across one process per CPU.
- **ADR**: record the gate changes in a new ADR.

## Capabilities

### New Capabilities

(none — this is a pure tooling/infrastructure change; `skip_specs: true` is set)

### Modified Capabilities

(none — no behavioral requirements change)

## Impact

- **Makefile**: `test` and `bdd` targets rewritten for parallelism.
- **`internal/computer`**: `New()` gains a cached ROM snapshot (a `sync.Once` or package-level init that assembles once and copies the resulting memory).
- **`features/godog_test.go`**: `world.reset()` uses the cached machine setup.
- **`.github/workflows/pull-request-checks.yml`**: no structural change, but the jobs themselves run faster.
- **`docs/adr/`**: new ADR documenting the gate-speed changes.
