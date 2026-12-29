# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

## Priority

What unblocks other items or is itself unblocked comes first, then the least complex. The sizes are estimates, made before any planning. Update this table when an item is added or removed.

| Order | Item | Size | Why here |
|---|---|---|---|
| 1 | item 7, specs that fail the strict check | Small | Asked for on 2026-12-28; only texts change, and it waits for nothing |
| 2 | item 5, DCC signals of a model railroad | Large | Asked for on 2026-12-27; the serial port is there |
| 3 | item 4, a game of nations like *Conquer* | Large | Asked for on 2026-12-27; feasible when smaller than the original |
| 4 | item 6, sudoku with a solver that reasons | Large | Asked for on 2026-12-27; the solver comes first, as it grades the puzzles |

## Items

Most items are from the review of 2026-12-27, which came after ADR 0168. Its bugs are fixed.

4. **A game of nations like *Conquer*.** *Conquer* by Ed Barlow and Adam Bryant (Usenet, 1987) is a game for many players on Unix terminals. Each leads a nation of humans, elves, dwarves or orcs on a map of sectors: people work farms, mines and towns, gold pays for armies and fleets, food prevents revolts, and there are diplomacy, magic, monsters and sieges. All give orders, then the world is updated for a turn. Here one person mostly plays against nations of the machine.
    - **What there is.** The [source of version 4](https://github.com/vejeta/conquer) has its rules in the help files `txt0` to `txt5`, and its permissions: the authors agreed to the GPL (Bryant in 2011, Barlow in 2016), and the release is GPL 3 or later. Use the ideas with code, text, name and numbers of our own, so that this license does not come with them; name the game in `NOTICE`. `npc.c` shows what its computer nations think about: which sectors to take, where to defend, and when to make peace or war.
    - **Feasible, but smaller.** The original is 24,000 lines of C, with up to 35 nations of 50 armies each, and 16 bytes or more for a sector. A map of 64×40 sectors at 8 bytes takes 20 KB, which fits in a bank beside the program; 6 nations of 16 armies at 8 bytes take under 1 KB. A turn may take some seconds, so the search of the machine is no problem. The size of the program is: it needs segments ([ADR 0091](adr/0091-mini-c-overlays.md)) or parts that load each other.
    - **In steps.** First the map, sectors, food, gold, armies and battles against 3 nations, in text mode with the keys of `vi`, and a saved game. Then diplomacy and sieges. Then fleets, magic and monsters, if the game is good without them. Leave out mail, passwords and the administrator.
5. **DCC signals of a model railroad.** A program that receives what goes over the track of a layout with Digital Command Control, shows it, and has rules that answer: when this comes, send that, or display something. [JMRI](https://www.jmri.org/) does this on large computers, with its LogixNG rules, and is the model for what a rule can be.
    - **What there is.** The standards of the NMRA describe the signal: [S-9.2](https://dccwiki.com/images/3/3c/NMRA_s-9.2_communications_standards_2004.pdf) the packets (a preamble of ones, bytes with a zero before each, and one to check them) and [S-9.2.1](https://nmra.com/sites/default/files/standards/sandrp/DCC/S/s-9.2.1_dcc_extended_packet_formats.pdf) what they say to engines and to accessories such as turnouts. The times of the bits are in S-9.1, still to be read. [DCC-EX](https://dcc-ex.com/reference/software/command-reference.html) is an open command station with commands as text between `<` and `>` on a serial line, and JMRI can drive it too.
    - **The way in and out.** The serial port ([ADR 0160](adr/0160-serial-port.md)) with text commands comes first: `six -serial host:port` to a command station or to a small bridge in front of its USB port, so nothing new is needed in the machine. To find out: whether a DCC-EX station also passes on packets that it did not send itself, or whether that needs a separate sniffer on the track. Reading the bits themselves is for the paper hardware ([hardware.md](hardware.md)): a half of a bit lasts about as long as 20 instructions, so a chip should do it and hand over whole packets. The rails never connect to the computer without an optocoupler, and the answers go through the command station, not onto the track.
    - **The program.** A core that turns packets into events (engine, speed, direction, functions, turnout) and is tested with recorded ones; a screen of what was heard last; and a file of rules in text, for example `when turnout 12 thrown then turnout 13 closed` or `then show "Yard full"`. A rule must not set itself off forever, and a key stops everything. A second step draws the track plan with `<shape.h>` and `<text.h>`.
    - **First task.** A recorded session and a fake command station in the tests, so that no layout is needed to build it, and nothing is sent to a real one until its owner says so.
6. **Sudoku with a solver that reasons.** A program that makes sudoku puzzles, lets a person solve them, and can solve them itself.
    - **Puzzles.** Easy, medium and hard, each with exactly one solution. The grade should come from which steps the solver needs, not only from how many numbers are given.
    - **To solve by hand.** A board with the notations that are common in solving: small candidate numbers in a cell, set by the person or filled in, and marks such as a highlighted number or a wrong entry. Hints on request, which name the next step and why it holds before they give the number away.
    - **The solver.** It reasons as a person does, so that it does not rely only on brute force: single candidates, the only place in a row, column or box, pairs and triples, pointing pairs, and perhaps X-wings. Only when none of these helps does it guess and go back. The same steps give the hints and the grade.
    - **First task.** The solver, with tests of its own in C ([ADR 0183](adr/0183-tests-in-the-machine.md)): one puzzle for each kind of step, and a measure of how long a hard one takes.
7. **Specs that fail the strict check.** `openspec validate --specs --strict` fails 18 of the 91 specs. All have the same warning, which only `--strict` counts as a failure: the text of a requirement is longer than 500 characters. There are 23 such requirements.
    - **Which.** Three in `kernal-text`, two each in `os-filesystem`, `os-shell` and `three-body-orbits`, and one each in `aux-banks`, `bin-tools`, `cc-driver`, `character-memory`, `christmas-demo`, `firmware-rom`, `headless-run`, `hex-monitor`, `memory-manager`, `native-assembler`, `processor-modules`, `railroad-game`, `serial-port` and `text-display`.
    - **How.** Split each into requirements that state one behavior, and move examples and edge cases into scenarios. No behavior changes and nothing is lost: each statement of the old text is in the new one, and every scenario stays.
    - **So that it stays so.** Perhaps a gate that runs the strict check when a file in `openspec/` changes. Nothing checks the specs now.
