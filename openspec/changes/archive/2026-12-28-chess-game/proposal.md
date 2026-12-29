# Proposal

## Why

The Atari 2600 played chess in 4 KB of ROM and 128 bytes of RAM (*Video Chess*, 1979). This machine has more of everything, but none of its examples thinks ahead: the opponents of `ttt` and `rails` look at one move or one way. Chess shows what a search in assembly can do beside a program in C.

## What Changes

- A new C program, `chess`: a person plays against the machine, with all rules, including castling, en passant, promotion and draws.
- One opponent with six levels. Each has a longer limit of time for a move.
- Two boards for the same game: `chess` draws in hires, with arrows or mouse; `chess -t` uses the text page, with moves typed as `e2e4`.
- The person chooses a side and a level, can take moves back, and can tell the machine to move at once.
- Moves and search are in assembly, and are tested by counting moves to a depth against published numbers (perft).

Out of scope: an opening book, saved games, two persons, thinking on the person's time, sound, a rating of its strength, and chess over the serial port.

## Capabilities

### New Capabilities

- `chess-game`: the rules, the opponent and its levels, both boards with their input, and the end of a game.

### Modified Capabilities

None.

## Impact

- New: `examples/bin/chess.c`, `examples/lib/chess/` (moves, search, pieces), `examples/test/chess_test.c`, `features/chess.feature`, `crates/examples/tests/all/chess.rs`, ADR 0196
- Changed: `NOTICE`, `README.md`, `docs/c.md`, the slides `examples`, `glance` and `next`
- No change to the ROM, the kernal, the memory map or the C library, and no new dependency
