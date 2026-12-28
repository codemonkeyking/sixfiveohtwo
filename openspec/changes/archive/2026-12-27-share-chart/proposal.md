# Proposal

## Why

The page of the shares showed only the prices of now, so nobody could see which railroad does well.

## What Changes

- A chart where the map is, with a line for each railroad over the turns and a mark at the price of now.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `railroad-game`: see the delta.

## Impact

- `examples/bin/rails.c` (240 bytes for the prices), `crates/examples/tests/all/rails.rs`
