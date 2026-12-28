# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

## Priority

What unblocks other items or is itself unblocked comes first, then the least complex. The sizes are estimates, made before any planning. Update this table when an item is added or removed.

| Order | Item | Size | Why here |
|---|---|---|---|
| 1 | item 12, faster gates | Medium | Every commit waits 3 to 4 minutes |
| 2 | item 20, one railroad for each piece of track in `rails` | Medium | Shared track is hard to see, and the crayon rail games do not allow it |
| 3 | item 21, which cities make which goods in `rails` | Small | A person has to visit every city to find out |
| 4 | item 22, share prices of `rails` as a picture | Small | Four numbers do not show how a railroad is doing |
| 5 | item 13, save a game of `rails` | Small | A game lasts longer than a sitting |
| 6 | item 14, more of `rails` | Large | The game is complete without it |
| 7 | item 28, the macOS job that gets no runner | Small | `main` looks broken when nothing is |
| 8 | item 15, other years in `lunar` | Medium | The card is for 2027 only |
| 9 | item 16, `if` and `for` in shell scripts | Medium | Scripts can only list commands |
| 10 | item 17, `sort` and `diff` | Small | Missing beside `grep`, `wc` and `head` |
| 11 | item 18, breakpoints and steps in the monitor | Large | The simulator has no debugger |
| 12 | item 19, the mouse in `vi`, and a gamepad | Medium | The ports are there |
| 13 | item 25, a game of falling blocks in text mode | Medium | Asked for on 2026-12-27; nothing waits for it |
| 14 | item 26, chess against the machine | Large | Asked for on 2026-12-27; the opponent comes first, then the two boards |
| 15 | item 27, a game of nations like *Conquer* | Large | Asked for on 2026-12-27; feasible when smaller than the original |

## Items

Most items are from the review of 2026-12-27, which came after ADR 0168. Its bugs are fixed. The items on track, goods and share prices of `rails` are from playing it.

12. **Faster gates.** Measure what `make check` spends where, and whether the C examples could share builds. The first stage of `cc` also runs twice after a build.
13. **Save a game of `rails`.** Save and load the state as a file, and keep the best results.
14. **More of `rails`.** Computers that plan more than one delivery ahead, track of others for a fee, and events such as floods and strikes.
15. **Other years in `lunar`.** The other eleven animals, chosen by the clock, with the date of the new year from a table.
16. **`if` and `for` in shell scripts.** With the exit status of a command as the condition. The shell has little room, so look at its second part first.
17. **`sort` and `diff`.** Both in C, on the heap that ADR 0166 added.
18. **Breakpoints and steps in the monitor.** Stop at an address, run one instruction, and show names from the symbols that `asm` knows. The ROM has little room, so it could be a program in `/bin`.
19. **The mouse in `vi`, and a gamepad.** `vi` could place the cursor and scroll by the mouse. The joystick port could take a gamepad of the host, which needs a dependency and so an ADR.
20. **One railroad for each piece of track in `rails`.** Pieces that touch a city can have more than one owner today, so that nobody can shut a city off, and they are drawn on top of each other. Let no two railroads use the same piece, as in the crayon rail games. Another rule must then keep cities open, such as a limit on the railroads or pieces at a small city, or a way in that stays free. The computers must follow it too, and the requirement "Track" changes.
21. **Which cities make which goods in `rails`.** The panel names the goods of a city only while the cursor is on it, and Tab goes round the cities of the contracts, without saying which of them make the goods. Add a helper: a page with each kind of goods and its cities, or a key that marks on the map where the goods of a contract are made and where they go.
22. **Share prices of `rails` as a picture.** The page of the shares shows only the price of now. Draw the prices of all railroads over the turns, as lines in their colors or as a market with a marker for each.
25. **A game of falling blocks in text mode.** Inspired by Tetris, like the many versions for terminals that Unix systems had in the early 1990s: pieces of four blocks fall into a well on the 80×24 text page, and full rows go away. Keys to move, turn and drop, the next piece, a score, levels that get faster, and a list of the best scores in a file. In C beside `snake`, with a name, look and code of its own.
26. **Chess against the machine.** The Atari 2600 had it as a cartridge, *Video Chess* (1979), with 4 KB of ROM and 128 bytes of RAM. A person plays against the machine, with all rules (castling, en passant, promotion, draws) and levels that take longer. One opponent, two boards: text and hires.
    - **The opponent.** Read first: Shannon, *Programming a Computer for Playing Chess* (Philosophical Magazine, 1950), for the value of a position and which moves to look at; a paper on alpha-beta pruning, still to be found; [Microchess](https://benlo.com/microchess/) by Peter Jennings (1976), chess in about 1 KB on a 6502; and the [commented disassembly of Video Chess](https://nanochess.org/video_chess.html). None of them was found to be in the public domain, and copies of Microchess have different licenses. So take ideas, not code or text, and name the sources in `NOTICE`. Moves and search in assembly ([ADR 0177](adr/0177-assembly-and-interrupts-in-c-programs.md)); measure positions a second before the levels are chosen. Test the moves by counting them to a depth against known numbers (perft).
    - **Text.** Pieces as letters on colored squares, moves typed as `e2e4`.
    - **Hires in color.** It looks feasible. 8 squares of 24 pixels make a board of 192 of the 200 rows, and leave 128 columns for moves and clocks with `<text.h>`. The 12 pieces take 7 KB of bank 1 as bytes, and one masked copy of the memory manager draws one, over any color of square. So drawing takes little time, and the search all the rest. The arrows or the mouse choose the squares. The first task is a still board, to confirm it.
27. **A game of nations like *Conquer*.** *Conquer* by Ed Barlow and Adam Bryant (Usenet, 1987) is a game for many players on Unix terminals. Each leads a nation of humans, elves, dwarves or orcs on a map of sectors: people work farms, mines and towns, gold pays for armies and fleets, food prevents revolts, and there are diplomacy, magic, monsters and sieges. All give orders, then the world is updated for a turn. Here one person mostly plays against nations of the machine.
    - **What there is.** The [source of version 4](https://github.com/vejeta/conquer) has its rules in the help files `txt0` to `txt5`, and its permissions: the authors agreed to the GPL (Bryant in 2011, Barlow in 2016), and the release is GPL 3 or later. Use the ideas with code, text, name and numbers of our own, so that this license does not come with them; name the game in `NOTICE`. `npc.c` shows what its computer nations think about: which sectors to take, where to defend, and when to make peace or war.
    - **Feasible, but smaller.** The original is 24,000 lines of C, with up to 35 nations of 50 armies each, and 16 bytes or more for a sector. A map of 64×40 sectors at 8 bytes takes 20 KB, which fits in a bank beside the program; 6 nations of 16 armies at 8 bytes take under 1 KB. A turn may take some seconds, so the search of the machine is no problem. The size of the program is: it needs segments ([ADR 0091](adr/0091-mini-c-overlays.md)) or parts that load each other.
    - **In steps.** First the map, sectors, food, gold, armies and battles against 3 nations, in text mode with the keys of `vi`, and a saved game. Then diplomacy and sieges. Then fleets, magic and monsters, if the game is good without them. Leave out mail, passwords and the administrator.
28. **The macOS job that gets no runner.** Now and then the checks fail with "The job was not acquired by Runner of type hosted even after multiple attempts", an internal server error, and a note on the capacity of macOS arm64 runners.
    - **What is known.** It is not our code. In the three failed runs of 2026-12-27 (52142219256, 52149421441 and 52216981053, two of them on `main`) the job `macos` was cancelled after 15 minutes without a runner or a single step, and all other jobs passed. Other projects [report the same](https://github.com/orgs/community/discussions/211885) since November 2026, also [for `macos-15`](https://github.com/actions/runner-images/issues/15291), and another label for arm64 does not reliably help. No statement of GitHub on the cause was found. The ruleset does not require this job, so a merge is not blocked, but the run is red.
    - **What to do.** By hand, `gh run rerun <run> --failed` starts only that job again. To decide: a small workflow that does this when `macos` ended without a step, at most twice for a run; or the job only on `main` and before a release. An Intel runner is no way out, as the app is for arm64, and a runner of our own on a public repository would run the code of strangers. Try first how often a second attempt gets a runner.
