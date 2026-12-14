# Tasks

## 0. Prerequisite

- [x] 0.1 Confirm add-kernal-wait is applied (`k_wait` is in `include/go65.h` and `lib/go65/kernal.s`). Stop if it is not

## 1. Game

- [x] 1.1 Write `examples/bin/snake.c` with a header comment (how to run, keys, rules), the field and score drawing, the snake ring buffer, and the occupancy grid
- [x] 1.2 Add the start wait with frame-count seeding, the tick loop (`k_frame`, key handling with reverse ignored, `k_wait`, step), and food placement
- [x] 1.3 Add eating (score, growth, speed 8 → 3 jiffies, doubled when moving vertically every 5 foods), collision and GAME OVER with Return to restart, and Esc/`q` quit (clear the page, `KEYLAT = 0`, return)
- [x] 1.4 Add an `internal/osfs` (or `internal/cc`) test that `examples/bin/snake.c` compiles and links for the go65 target

## 2. Behavior

- [x] 2.1 Write `features/snake.feature` with scenarios from `specs/snake-game/spec.md`: opening screen, no move before a key, step, turn, reverse ignored, wall GAME OVER, and quit
- [x] 2.2 Add a Godog step for passing frames with no key only if 2.1 needs one, and keep it next to the existing session steps

## 3. Docs

- [x] 3.1 Add `snake` to `docs/c.md` (Running) and to the README examples list
- [x] 3.2 Update the deck `examples` and `next` slides

## 4. Integration

- [x] 4.1 Run `make test`, `make lint`, and `make bdd`, and fix any failures
