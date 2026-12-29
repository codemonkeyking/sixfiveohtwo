# Proposal

## Why

`lunar` is a card for 2027 only: the goat, its character in the couplet and the greeting are fixed. From the spring of 2027 on it is out of date.

## What Changes

- The card is for the Lunar New Year that is next by the clock, or for the one whose 15 days of festival are not over.
- The other eleven animals, each cut from gold paper like the goat, with its character in the couplet and its name in the greeting.
- A table of the new year's dates from 2026 to 2060. The greeting shows the date.
- `lunar 2030` shows the card of another year in the table. A year outside it, by argument or by clock, is an error with the year in the message.

The doors, dragon, fireworks, lanterns and tunes stay as they are.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `lunar-new-year-card`: the animal, the couplet and the greeting follow the year, which the clock or an argument chooses.

## Impact

- `examples/bin/lunar.c`, a new `examples/lib/lunar/animals.h`, a new `examples/test/lunar_test.c`, `crates/examples/tests/all/lunar.rs`
- ADR 0198, `README.md`, `docs/c.md`, the slides `examples`, `glance` and `next`
