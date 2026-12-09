# Proposal

## Why

CLS, PLOT, CHROUT, SETCOL, and RDKEY are enough to draw a board and take a 1–9 key. There is no kernal random, and no example that plays a full interactive game. Tic-tac-toe is the smallest program that proves those JSRs plus a new RND entry.

## What Changes

- Add RND (`$FFE4`): next 8-bit value in A from a 16-bit seed at `$0C`/`$0D`. Not **BREAKING** (unused JMP gap before CLS).
- Add `examples/ttt.asm` at `$0C00`: 3×3 board, human is X, computer is O and moves first. Basic strategy (win, block, center, else RND among empty). Keys `1`–`9`. Occupied or other keys retry. End with X wins / O wins / draw then RTS.
- Host runner `examples/ttt.js` reprints the page at each RDKEY pause and feeds stdin.
- Name RND on the jump table, map, README, `docs/kernal.md`. ADR 0039.
- Who-goes-first at random is **out of scope** (later).

## Capabilities

### New Capabilities

- `tic-tac-toe`: Human-vs-computer 3×3 using kernal text and RDKEY.

### Modified Capabilities

- `kernal-text`: RND at `$FFE4` from seed `$0C`/`$0D`.
- `character-memory`: Map names RND `$FFE4` and seed `$0C`/`$0D`.
- `text-display`: Tic-tac-toe example is named like hello/lorem.
- `project-readme`: Kernal line and layout name RND and `examples/ttt.asm`.

## Impact

- `rom/kernal.asm` RND body and JMP `$FFE4`.
- `examples/ttt.asm`, `examples/ttt.js`.
- Unit tests: RND sequence from a poked seed; TTT via `jsrHosted` injected keys.
- Docs and ADR 0039. No new npm dependencies.
