# Tasks

## 1. RND

- [x] 1.1 Add `rnd` in `rom/kernal.asm` with JMP at `$FFE4`, seed `$0C`/`$0D`. Verify two JSRs from seed `$01`/`$00` match, the seed changes, and `$0400` stays `$00`.

## 2. Game

- [x] 2.1 Add `examples/ttt.asm` that opens with O in cell 5, then RDKEY. Verify a hosted run pauses at `$FD0C` with center `O`.
- [x] 2.2 Map keys `$31`–`$39` to cells; ignore occupied and non-digits. Verify `$31` writes `X` in cell 1 and `$35` leaves the center `O` and still pauses.
- [x] 2.3 Computer move: win, then block, then RND among empty. Verify after `X` in 1 and 2 with 3 empty, the next O is cell 3.
- [x] 2.4 Print X wins / O wins / draw and RTS. Verify a filled board with no line returns RTS and the page names a draw.

## 3. Host and docs

- [x] 3.1 Add `examples/ttt.js` that reprints `formatTextPage` on each RDKEY pause and reads stdin. Verify the file JSRs `runHosted` or equivalent pause handling.
- [x] 3.2 Name RND `$FFE4` and seed `$0C`/`$0D` in `docs/kernal.md`, `docs/memory-map.md`, and the README. Name `examples/ttt.asm`. Add ADR 0039. Verify 0039 is listed.

## 4. Integration

- [x] 4.1 Run `npm test`, `npm run lint`, `npm run test:bdd`, and `npm audit`. Verify they pass.

## Workflow follow-up

- Archive the change after the project's review requirements are satisfied.
