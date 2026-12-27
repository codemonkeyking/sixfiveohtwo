# Proposal

## Why

`vi` cannot repeat a change, and `d`, `c` and `y` take only `w`, `$` and their own letter. Both are used all the time, and each missing pair needs a special case today.

## What Changes

- `.` repeats the last change, with the text that was typed. A count before it replaces the count of the change.
- `d`, `c` and `y` take any motion: `h j k l w b e 0 $ G gg H L f t % / ? n N`. `j`, `k`, `G`, `gg`, `H` and `L` take whole lines. A count can stand before the operator, the motion, or both.
- New motions: `e` (end of the word), `f` and `t` (to or before a character in the line), `%` (the matching bracket).
- Text put with `p` may now hold line ends in its middle.

Not planned: `F`, `T`, `;` and `,`, which nobody asked for yet, and visual mode.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `asm-editor`: repeat, operators with any motion, and the new motions.

## Impact

`examples/bin/vi.asm`, `crates/monitor/tests/vi.rs`, `features/asm-editor.feature`, README, `docs/os.md`, `docs/memory-map.md`, the backlog, the slides `vi`, `glance` and `next`, ADR 0155.
