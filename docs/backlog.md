# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

## Priority

What unblocks other items or is itself unblocked comes first, then the least complex. The sizes are estimates, made before any planning. Update this table when an item is added or removed.

| Order | Item | Size | Why here |
|---|---|---|---|
| 1 | item 21, which cities make which goods in `rails` | Small | A person has to visit every city to find out |
| 2 | item 22, share prices of `rails` as a picture | Small | Four numbers do not show how a railroad is doing |
| 3 | item 13, save a game of `rails` | Small | A game lasts longer than a sitting |
| 4 | item 14, more of `rails` | Large | The game is complete without it |
| 5 | item 28, the macOS job that gets no runner | Small | `main` looks broken when nothing is |
| 6 | item 15, other years in `lunar` | Medium | The card is for 2027 only |
| 7 | item 16, `if` and `for` in shell scripts | Medium | Scripts can only list commands |
| 8 | item 17, `sort` and `diff` | Small | Missing beside `grep`, `wc` and `head` |
| 9 | item 18, breakpoints and steps in the monitor | Large | The simulator has no debugger |
| 10 | item 19, the mouse in `vi`, and a gamepad | Medium | The ports are there |
| 11 | item 25, a game of falling blocks in text mode | Medium | Asked for on 2026-12-27; nothing waits for it |
| 12 | item 26, chess against the machine | Large | Asked for on 2026-12-27; the opponent comes first, then the two boards |
| 13 | item 27, a game of nations like *Conquer* | Large | Asked for on 2026-12-27; feasible when smaller than the original |
| 14 | item 29, DCC signals of a model railroad | Large | Asked for on 2026-12-27; the serial port is there |

## Items

Most items are from the review of 2026-12-27, which came after ADR 0168. Its bugs are fixed. The items on track, goods and share prices of `rails` are from playing it.

13. **Save a game of `rails`.** Save and load the state as a file, and keep the best results.
14. **More of `rails`.** Computers that plan more than one delivery ahead, track of others for a fee, and events such as floods and strikes.
15. **Other years in `lunar`.** The other eleven animals, chosen by the clock, with the date of the new year from a table.
16. **`if` and `for` in shell scripts.** With the exit status of a command as the condition. The shell has little room, so look at its second part first.
17. **`sort` and `diff`.** Both in C, on the heap that ADR 0166 added.
18. **Breakpoints and steps in the monitor.** Stop at an address, run one instruction, and show names from the symbols that `asm` knows. The ROM has little room, so it could be a program in `/bin`.
19. **The mouse in `vi`, and a gamepad.** `vi` could place the cursor and scroll by the mouse. The joystick port could take a gamepad of the host, which needs a dependency and so an ADR.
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
29. **DCC signals of a model railroad.** A program that receives what goes over the track of a layout with Digital Command Control, shows it, and has rules that answer: when this comes, send that, or display something. [JMRI](https://www.jmri.org/) does this on large computers, with its LogixNG rules, and is the model for what a rule can be.
    - **What there is.** The standards of the NMRA describe the signal: [S-9.2](https://dccwiki.com/images/3/3c/NMRA_s-9.2_communications_standards_2004.pdf) the packets (a preamble of ones, bytes with a zero before each, and one to check them) and [S-9.2.1](https://nmra.com/sites/default/files/standards/sandrp/DCC/S/s-9.2.1_dcc_extended_packet_formats.pdf) what they say to engines and to accessories such as turnouts. The times of the bits are in S-9.1, still to be read. [DCC-EX](https://dcc-ex.com/reference/software/command-reference.html) is an open command station with commands as text between `<` and `>` on a serial line, and JMRI can drive it too.
    - **The way in and out.** The serial port ([ADR 0160](adr/0160-serial-port.md)) with text commands comes first: `six -serial host:port` to a command station or to a small bridge in front of its USB port, so nothing new is needed in the machine. To find out: whether a DCC-EX station also passes on packets that it did not send itself, or whether that needs a separate sniffer on the track. Reading the bits themselves is for the paper hardware ([hardware.md](hardware.md)): a half of a bit lasts about as long as 20 instructions, so a chip should do it and hand over whole packets. The rails never connect to the computer without an optocoupler, and the answers go through the command station, not onto the track.
    - **The program.** A core that turns packets into events (engine, speed, direction, functions, turnout) and is tested with recorded ones; a screen of what was heard last; and a file of rules in text, for example `when turnout 12 thrown then turnout 13 closed` or `then show "Yard full"`. A rule must not set itself off forever, and a key stops everything. A second step draws the track plan with `<shape.h>` and `<text.h>`.
    - **First task.** A recorded session and a fake command station in the tests, so that no layout is needed to build it, and nothing is sent to a real one until its owner says so.
