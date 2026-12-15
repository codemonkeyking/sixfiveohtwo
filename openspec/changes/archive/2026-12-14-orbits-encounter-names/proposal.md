# Proposal

## Why

`orbits` flies Voyager 2 past four planets but says nothing when it happens, and its date shows only `77-08`. A viewer cannot tell which planet Voyager is passing or what year it is once the two-digit year wraps.

## What Changes

- Label the lower left corner. It reads `Launch 1977-08` from the start. At the flyby turn for Jupiter, Saturn, Uranus or Neptune it changes to that planet's name and the mission date at that moment, such as `Jupiter 1979-07`. Each label is cleared one mission year after its event, so the corner is empty between labels.
- Use the program's own flyby detection (the turn already fires once per planet at closest approach), not a table of historical dates. The names then agree with where Voyager actually is in the model.
- Show the full year in the mission date, `1977-08` and onward, in place of `77-08`. Move the date left to fit the two extra characters.
- Add the title, date, and encounter name behaviors to the `three-body-orbits` spec, which does not describe them yet.

Out of scope: moon or instrument names, a label for any other event, and changing the flyby physics or the fitted dates.

## Capabilities

### New Capabilities
<!-- None. -->

### Modified Capabilities
- `three-body-orbits`: adds requirements for the green title, the mission date with a full year, and the launch and encounter labels.

## Impact

- `examples/orbits.asm` (flyby hook, name table, label buffer, wider date), `internal/computer/computer_test.go` (the existing date test changes to four-digit years, new name tests), the `examples` deck slide.
- No kernal, memory-map, or ADR change; HCHAR and the palette slot 12 are reused.
