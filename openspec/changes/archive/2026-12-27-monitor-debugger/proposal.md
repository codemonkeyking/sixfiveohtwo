# Proposal

## Why

The simulator has no debugger: a program runs to its end, and addresses have no names.

## What Changes

- Monitor commands `BP`, `S`, `N`, and `G` without an address.
- `mon` with a source also loads its names: `@name` in place of an address, and names in listings.
- A program started by `G` gets the keys it waits for.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `hex-monitor`: the commands, and listings that ask for names.

## Impact

- `rom/monitor.asm`, `rom/monext.asm`, `crates/monitor`, names from `crates/assemble` and `crates/osfs`, ADR 0187, `docs/testing.md`
