# Design

## Context

See proposal.md for why, and the spec for all rules and numbers. What shapes the approach:

- `snake.c` shows how an action game takes its pace: `k_frame()` shows the page and latches at most one key, and the host sleeps off a `k_wait()` at the next frame.
- `rails.c` keeps its best results as structs in a file, and its rules are tested in the machine by including the source (`examples/test/rails_test.c`).
- The `Disc` of the example tests lets programs write only under `/lib/rails/`.
- `fopen` does not make directories, and git keeps no empty one.

## Goals / Non-Goals

**Goals:**
- Rules that tests can call without a screen, keys or time.
- A program without segments, which fits in main memory as `snake` does.

**Non-Goals:**
- Code shared with `snake`: a helper of a few lines is copied rather than made a library.
- Assembly. mini-C is fast enough for four blocks a frame; measure before changing that.

## Decisions

- **Own name, look and numbers.** Rules of a game are free to use, but the look of a known one may not be. A US court found so for a copy of Tetris (*Tetris Holding v. Xio Interactive*, 2012), and among what it named were the size of the field and the preview of the landing place. So: `quarry`, a pit 12 wide and not 10, stones as textures (`##`, `%%`, `@@`…) in earthy colors and not the known ones, no landing preview, own points and own code. The next stone stays, as it was asked for. ADR 0195 records it, and `NOTICE` says that the game is not affiliated. This is caution, not legal advice.
- **Two columns for a block.** A text cell is about twice as tall as wide, so blocks look square. The pit is then 24 columns, with room for texts at both sides.
- **The pit is an array of 20×12 bytes**, 0 or the kind of stone. The page is only written, never read back, as in `snake`. A moving stone redraws only its own blocks; the whole pit is drawn after rows went away and after a pause.
- **Stones are a table**: for each kind and quarter turn four blocks as offsets, 7×4×4 bytes. One function, `fits(kind, turn, x, y)`, decides moves, turns, falling, landing and the end of a game. Rejected: turning by arithmetic, which needs a center for each kind.
- **One jiffy a turn of the loop**: `k_frame()`, take a key, act, count down to the next fall, `k_wait(1)`. A key acts within a frame at every level. Rejected: waiting for the whole interval as `snake` does, as only one key would count in each half second. The interval counts waits, so drawing makes it a little longer. Rejected for that: the timer, which would add an interrupt for a difference that nobody sees.
- **Kinds by chance, with one second try** when a kind comes twice in a row. `k_rnd()` values from 252 are skipped, so that all seven are equally likely before that.
- **Rules apart from what is seen.** `clear_rows()`, `points()`, `interval()`, `turn_stone()` and `place_score()` change variables only; the loop draws and plays sounds. A test includes `quarry.c` with `main` renamed.
- **The best scores are a mark of four bytes, a count and eight structs**, in `/lib/quarry.best`, beside the directories in `/lib`, so no directory has to exist. Another mark, a count above 8 or a short file means an empty list. Rejected: text, since `atoi` is signed and stops at 32767. The file is in `.gitignore`.
- **The disc of the tests takes a list of places to write**, with this file beside `/lib/rails/`.

## Risks / Trade-offs

- [Drawing in C may take longer than a jiffy at level 10] → a test measures the cycles between falls at level 10, and fails above twice the 3 jiffies.
- [Marking full rows holds the game for a moment] → 8 jiffies, and keys pressed then are dropped, so that they do not move the next stone.
- [A held Down key goes on into the next stone] → accepted; terminals send no key release.
- [Random stones make tests brittle] → rules are tested with chosen kinds, and only sessions use a seed, which is fixed by the frame of the first key.
