# Proposal

## Why

To make a C program faster one has to know which functions take the time. Each large example did it with scripts that were thrown away.

## What Changes

- `six -profile file` prints the cycles of each routine of a `.asm` or `.c` source.
- `six -screenshot file.png -ticks 60,300` also writes pictures at those ticks.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `headless-run`: the profile, and pictures at ticks.

## Impact

- `crates/{assemble,cc,monitor,six}`, `README.md`, `docs/c.md`, ADR 0176
