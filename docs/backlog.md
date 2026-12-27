# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

## Priority

What unblocks other items or is itself unblocked comes first, then the least complex. The sizes are estimates, made before any planning. Update this table when an item is added or removed.

| Order | Item | Size | Why here |
|---|---|---|---|
| 1 | item 2, a window test that can hang | Small | A stuck test holds its processes until someone looks |
| 2 | item 3, initializers that `mcc` cuts or refuses | Small | A program gets a wrong value |
| 3 | item 4, a changed header does not build again | Medium | The program that runs is not the one on the disk |
| 4 | item 5, whole random programs as a guard | Small | Guards the items on smaller code |
| 5 | item 6, shorter branches from `mcc` | Medium | The largest saving found, and it is faster too |
| 6 | item 7, smaller compares, constants and globals from `mcc` | Medium | With the item above an estimated 8% of the 30.9K of `cpp` |
| 7 | item 8, several values on a `.byte` line | Small | Every build of a program with tables waits for it |
| 8 | item 9, `MCFAR` past 85 calls | Small | Rare, but it goes wrong without a message |
| 9 | item 10, limits of `mcc` | Medium | Programs can be written around them |
| 10 | item 28, progress while `cc` builds | Small | A long build looks as if it hangs |
| 11 | item 11, cycles for each function of a C program | Medium | Speeds up the work on the items below |
| 12 | item 12, assembly beside a C program | Medium | Unblocks a faster `rails` and the libraries below |
| 13 | item 13, a library that plays tunes | Medium | `carols`, `xmas` and `lunar` each have a player |
| 14 | item 14, libraries for pictures, panels and outlines | Large | Two or three examples have each of them already |
| 15 | item 15, hires text that is faster | Medium | Games redraw much of it |
| 16 | item 16, the last lost ticks of `xmas` | Medium | 36 of 3,600, hard to see |
| 17 | item 17, faster gates | Medium | Every commit waits 3 to 4 minutes |
| 18 | item 25, one railroad for each piece of track in `rails` | Medium | Shared track is hard to see, and the crayon rail games do not allow it |
| 19 | item 26, which cities make which goods in `rails` | Small | A person has to visit every city to find out |
| 20 | item 27, share prices of `rails` as a picture | Small | Four numbers do not show how a railroad is doing |
| 21 | item 18, save a game of `rails` | Small | A game lasts longer than a sitting |
| 22 | item 19, more of `rails` | Large | The game is complete without it |
| 23 | item 20, other years in `lunar` | Medium | The card is for 2027 only |
| 24 | item 21, `if` and `for` in shell scripts | Medium | Scripts can only list commands |
| 25 | item 22, `sort` and `diff` | Small | Missing beside `grep`, `wc` and `head` |
| 26 | item 23, breakpoints and steps in the monitor | Large | The simulator has no debugger |
| 27 | item 24, the mouse in `vi`, and a gamepad | Medium | The ports are there |

## Items

Items 1 to 24 are from the review of 2026-12-27, which came after ADR 0168, 25 to 27 from playing `rails`, and 28 from building with `cc`. Items 1 to 4 and 9 are bugs, 5 to 8 and 15 to 17 are about size and speed, 10 to 14 are tools and libraries that the examples missed, and the rest are features.

2. **A window test that can hang.** `the_stick_of_the_window_reaches_the_program` in `crates/six/tests/windows.rs` waits without a deadline. One was found still hanging from an earlier session. Give it a deadline that stops the program and fails.
3. **Initializers that `mcc` cuts or refuses.** `unsigned char c = 300;` and `{262, 1}` are cut to a byte without a message. `int *p = &a[2];` and `a + 2` are refused as initializers of globals, though both are constants to the assembler.
4. **A changed header does not build again.** In native mode the shell compares a program only with its own source. After an edit of `h.h`, a `p.c` that includes it still runs the old build. `cpp` knows the files it read and could leave their names beside the build.
5. **Whole random programs as a guard.** `random.rs` tests expressions only. A throwaway generator of whole programs (functions, loops, arrays, structs, `-paged`) ran about 500 through `mcc` during the review, and all values were right. Keep one in `crates/examples`, with a fixed seed and few enough programs for the gate.
6. **Shorter branches from `mcc`.** A test writes a branch over a `JMP`. 393 of the 447 in `cpp` and 184 of the 220 in `xmas` reach their target with a short branch, which would save about 1,179 and 552 bytes. Either `mcc` counts the distance, or `asm` gets a branch that grows when it must.
7. **Smaller compares, constants and globals from `mcc`.** A test after a compare loads `MCAC` and `MCACH` again, though the flags have the answer. Constants are 8 bytes of `LDA` and `STA` (217 in `cpp`, 202 in `xmas`), where a small one could be `LDA #x`, `JSR MCKB`. Globals on the right side lack the fused forms that locals have.
8. **Several values on a `.byte` line.** `mcc` writes one value per line, 2,600 lines for `xmas`. `asm` takes 1,081 of the 2,101 million cycles of that build and reads line by line.
9. **`MCFAR` past 85 calls.** The stack of calls between segments is one page with 3 bytes for each call. It wraps past 85 of them, so a deep recursion over segments in a program returns to the wrong place. Stop with a message.
10. **Limits of `mcc`.** The variables of a function are limited to 250 bytes, names to 15 characters, structs do not go by value, and `extern` inside a function is refused. Warnings for a missing `return`, a cut value and an unused variable would find mistakes that now show only when the program runs.
11. **Cycles for each function of a C program.** The work on `xmas`, `lunar` and `rails` used throwaway scripts that counted cycles for each function and took a picture at chosen ticks. As options of `six` (`-profile`, and `-screenshot` at more than one tick) they would be there for the next program.
12. **Assembly beside a C program.** A program can only use assembly from `/lib/mcc`. With a `.asm` file of its own it could have a fast inner loop; the search for routes in `rails` would gain most. The same way in could give interrupt handlers in C.
13. **A library that plays tunes.** One player with voices, envelopes and a table of notes, and a tool that turns abc notation into that table. The tunes of `lunar` came from abc and were turned by hand.
14. **Libraries for pictures, panels and outlines.** A cache of byte pictures in bank 1, panels and menus with small text for games, and polygons with a stroke font. Each exists in `xmas`, `lunar` or `rails` in a form of its own. With `.need` a program pays only for what it uses.
15. **Hires text that is faster.** A character costs about 2,200 cycles, so a line of 40 takes five ticks. A path for whole bytes on a plain background would be the common case.
16. **The last lost ticks of `xmas`.** A new note costs 5,000 to 12,000 cycles in one pass. Work it out in the pass before.
17. **Faster gates.** Measure what `make check` spends where, and whether the C examples could share builds. The first stage of `cc` also runs twice after a build.
18. **Save a game of `rails`.** Save and load the state as a file, and keep the best results.
19. **More of `rails`.** Computers that plan more than one delivery ahead, track of others for a fee, and events such as floods and strikes.
20. **Other years in `lunar`.** The other eleven animals, chosen by the clock, with the date of the new year from a table.
21. **`if` and `for` in shell scripts.** With the exit status of a command as the condition. The shell has little room, so look at its second part first.
22. **`sort` and `diff`.** Both in C, on the heap that ADR 0166 added.
23. **Breakpoints and steps in the monitor.** Stop at an address, run one instruction, and show names from the symbols that `asm` knows. The ROM has little room, so it could be a program in `/bin`.
24. **The mouse in `vi`, and a gamepad.** `vi` could place the cursor and scroll by the mouse. The joystick port could take a gamepad of the host, which needs a dependency and so an ADR.
25. **One railroad for each piece of track in `rails`.** Pieces that touch a city can have more than one owner today, so that nobody can shut a city off, and they are drawn on top of each other. Let no two railroads use the same piece, as in the crayon rail games. Another rule must then keep cities open, such as a limit on the railroads or pieces at a small city, or a way in that stays free. The computers must follow it too, and the requirement "Track" changes.
26. **Which cities make which goods in `rails`.** The panel names the goods of a city only while the cursor is on it, and Tab goes round the cities of the contracts, without saying which of them make the goods. Add a helper: a page with each kind of goods and its cities, or a key that marks on the map where the goods of a contract are made and where they go.
27. **Share prices of `rails` as a picture.** The page of the shares shows only the price of now. Draw the prices of all railroads over the turns, as lines in their colors or as a market with a marker for each.
28. **Progress while `cc` builds.** The shell shows the line of each stage (`cpp`, `mcc`, `asm`) as it starts, and then nothing until the stage ends, which for a large program takes long. Show that it goes on: a short log that names the stage, such as `2/3 mcc rails.c`, a dot for every so many lines or functions, and the time or size at the end. The output of `cpp` goes to a file, so its dots need `/dev/tty`. Give it a way to be quiet, and keep the cost in cycles small.
