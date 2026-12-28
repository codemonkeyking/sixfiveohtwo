# Proposal

## Why

GitHub now and then has no macOS runner for the job `macos` and cancels it after 15 minutes, so a run is red when nothing is wrong. Three runs of 2026-12-27 ended like this, two of them on `main`.

## What Changes

- A second workflow starts the failed jobs of a run again when no failed job had begun a step, at most twice for a run.
- `scripts/rerun.sh` decides, and is tested without GitHub.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `pull-request-checks`: jobs without a runner are started again.

## Impact

- `.github/workflows/rerun-without-runner.yml`, `scripts/rerun.sh`, `crates/testroot/tests/gates.rs`, ADR 0184
