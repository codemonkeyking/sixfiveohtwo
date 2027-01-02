# C programs

The OS shell runs C programs. `cpp`, `mcc` and `asm`, which are programs of the machine themselves, build them ([ADR 0159](adr/0159-no-more-cc65.md)); [mini-c.md](mini-c.md) says what of the language they know, and [six-h.md](six-h.md) what `<six.h>` has. C programs use the same memory map, kernal and syscalls as `.asm` programs.

## Running

```sh
make run          # mounts examples/ as /
/$ ./hello.c      # HELLO
/$ cecho one two  # /bin/cecho.c: 3 one two
/$ cplot          # hires XOR pattern until a key
/$ snake          # text-mode snake: arrows or WASD, Esc or q quits
/$ quarry         # text-mode falling blocks: arrows or WASD move, turn and lower a stone, space drops it, P pauses, Esc or q quits; the best scores stay in /lib/quarry.best
/$ chess          # chess against the machine: arrows and Return or the mouse choose squares; N new game, S changes sides, U takes a move back, L and 1 to 6 set the level, Space has the machine move now, Q quits
/$ chess -t       # the same on the text page: type e2e4, or e7e8n for a knight, and Return; the commands need Return too
/$ sudoku         # makes an easy, medium or hard sudoku: arrows or the mouse choose a cell, 1 to 9 set it and 0 empties it; P switches to small candidates and back, A fills them all in, F and a digit highlight it, C marks wrong entries, U takes a change back, H gives a hint and H again carries it out, S solves until a key is pressed, N begins a new one, Esc or Q quits
/$ sudoku file    # the puzzle in a file: 81 cells in rows, a digit or . or 0 for an empty one; blanks and line ends do not count
/$ realms         # a game of nations against three realms of the machine: h j k l or arrows move, F M T make a farm, mine or town, R raises soldiers, m takes an army and s splits it, E ends the season, V changes the view, ? shows all keys, :w saves and :q leaves
/$ ages           # a game of cities and discoveries against three peoples of the machine, which know the whole map, and barbarians: h j k l, y u b n or arrows move, w takes the next unit and m the one here, B founds a city, O makes a road and I fields or a mine, G sends a unit far, r lets it rest, Return opens it, T shows the tree, E ends the turn, ? shows all keys, :w saves and :q leaves
/$ tower          # shows a model railroad, in a six with -dcc; Q quits
/$ tower -s yard  # the same with the rules of the file yard, which may send; Space stops everything
/$ swarm          # hires sprite game: hold an arrow to fly (in a terminal A/D steer, S stops), space fires, Esc or q quits
/$ clock          # hires analog clock with the date and time on top; any key quits
/$ carols         # twenty Christmas songs for organ in random order; any key quits
/$ xmas           # hires Christmas tree with sprite ornaments and smoke, mountains and a turning sky; a gift train pulls in to a recorded whistle, then the same songs, and Santa flies past; any key quits
/$ xmas -n 1      # the same with one song by chance, 1 to 20
/$ rails          # Lakes & Tidewater, a railroad game for one to four on a map of the Northeast; it asks how many people and computers play
/$ rails 1 3      # one person against three computers; rails 0 4 plays by itself. Q saves a game, and rails asks whether to go on with it
/$ abc -s t.abc   # turns a tune in abc notation into a table for <tune.h>, here as asm source
/$ lunar          # a Lunar New Year card: red doors open on the animal of the year in gold, lanterns, fireworks and a dragon dance, to five traditional tunes; lunar 2030 shows another year; any key quits
```

A path ending in `.c` is built and run. A bare name looks for `/bin/name`, then `/bin/name.asm`, then `/bin/name.c`. How it is built depends on `-build`:

- **`native`**, the default in a window: the shell runs `run`, which queues `cpp`, `mcc` and `asm` and then the program ([ADR 0100](adr/0100-native-exec-build.md)). You see each step. `name.img`, `.name.i`, `.name.asm` and `.name.d` stay beside the source. They are made again when the source or a file that it includes is newer; `.name.d` lists those ([ADR 0170](adr/0170-edited-includes-build-again.md)). After the build the shell runs the command again as it was typed, with its pipe and redirects ([ADR 0165](adr/0165-build-then-run-the-line-again.md)). What comes before the program in a pipe runs twice then.
- **`host`**, the default with `-headless`: the same tools build it in a second machine, out of sight, in a temporary directory ([ADR 0159](adr/0159-no-more-cc65.md)). Nothing is written beside the source, and pipes and redirects work at once. The image is kept in `$SIX_CACHE`, else `six` in the user's cache directory, with a sum of all that made it: the tools, `/lib/mcc`, the source and the files it includes. Change any and it is built again.

Either way the root needs `cpp`, `mcc`, its second half `mcg65`, and `asm` in `/bin` and the library in `/lib/mcc`, as `examples/` has. Without them it says `path: no C compiler: /bin/mcc is missing`. `#include "..."` resolves from the source's directory, and nothing outside the root is read. An error prints as `path: file.c:line: message`, and memory stays unchanged.

## A model railroad

`tower` watches a model railroad, shows its turnouts, and answers with rules ([ADR 0202](adr/0202-rules-for-a-model-railroad.md)). It uses the DCC port ([ADR 0201](adr/0201-a-port-to-a-model-railroad.md)), which reads one of two things.

**LocoNet**, through a USB interface such as the Digitrax PR4, whose device is the address:

```sh
ls /dev/cu.usbmodem*                        # the interface, on macOS
six -dcc /dev/cu.usbmodemXXXX -root examples
/$ tower
```

Close JMRI first, as only one program can have the device. If nothing is heard, the interface may be set as a programmer: connect it once with JMRI as a LocoNet interface. The page shows `power ?` until the power is switched or a throttle chooses an engine.

**Packets of Digital Command Control**, as lines of text over TCP. No hardware for that is here yet, but `nc` can play a track:

```sh
nc -l 4799                                  # in one terminal
six -dcc 127.0.0.1:4799 -root examples      # in another
/$ tower                                    # then type 83 FE 7D into nc: turnout 12 is thrown
```

**It is no safety device.** Trains can move or not stop when a packet is lost, when `six` ends or when a cable comes loose. Stay at the railroad, with the power switch within reach.

- `tower rules` reads a file of rules. Without `-s` it shows what they would send, marked `not sent`, and sends nothing.
- `tower -s rules` sends. Try the rules without `-s` first.
- Space switches all rules off, and with `-s` stops all engines. `g` lets the rules go on, but starts no engine. `q` leaves.

A rule is a line: `when`, a condition, `then`, an action. A line that begins with `#` is a comment.

```
# Conditions: a turnout, or the power of the track
when turnout 12 thrown then turnout 13 closed
when turnout 12 closed then show "Main line"
when power on then show "Good morning"
when power off then show "The track is dark"

# Any action can come later
when turnout 3 thrown then turnout 4 thrown after 2.5
when turnout 9 thrown then stop
```

- Turnouts have the numbers 1 to 2040. `stop` stops all engines at once. There is no action that starts one.
- A rule is carried out when its condition becomes true, not when it is only said again, and never for a turnout that `tower` itself has moved.
- Times are 0.1 to 60 seconds, and 16 actions can wait at once. A turnout that `tower` moves takes one of these places for a tenth of a second, until its output goes off.
- A rule that is carried out eight times in ten seconds is switched off, as it probably goes in a circle. `g` switches it on again.
- LocoNet tells whether the track has power. With packets it has power while they come, and a second without any means that it is off.

## The tools

`mcc`, `cpp`, `asm`, `cc`, `run` and `make` are written in C, and only they can build themselves. Their images are in the repository, in `examples/bin`. After a change to their sources, or to the library in `examples/src/lib`, run `make tools`: it packs the library into `lib/mcc` ([ADR 0164](adr/0164-programs-get-what-they-use.md)), builds all six with the present ones, then with the results, until nothing changes, in about a minute. It builds the ROM image with `asm` too ([ADR 0161](adr/0161-prebuilt-rom-image.md)). A test fails when an image is not what its source gives.

## Memory

| Range | Use |
| --- | --- |
| `$00C0`–`$00FF` | The runtime's zero page; reserved for C |
| `$0300`–`$03FF` | Where calls between overlay segments return to, in a program that has them |
| `$0A00`–… | Startup and library, code, read-only data, data, and globals that start as zero |
| … – `$BAFF` | Free. A program that does not fit says `mcc: data reaches the shell` |
| `$C800`–`$CFFF` | The stack of arguments and locals (2 KiB), down from `$CFFF` |

Kernal scratch `$00`–`$09` and the syscall slots `$A0`–`$AF` are below `$C0`, so kernal calls never clobber C state. There is no heap. For more memory there are the aux banks and the RAM under the ROM ([six-h.md](six-h.md)).

## Startup and exit

The shell JSRs `$0A00`. Startup sets the stack, zeroes the globals and calls `main(argc, argv)`. `argv[0]` is the command word, and `argv[1..]` are the words after it, up to 126; a quoted word is one of them. The table is at `$0700` ([ADR 0128](adr/0128-shell-wildcards.md)). When `main` returns, or the program calls `exit`, every open stream is written out and closed and the program RTSes to the shell. The status is what `main` returns or `exit` gets, and 0 when `main` ends without a `return`. The shell has it in `$?`.

## Console and files

- `printf`, `puts` and `putchar` print. `'\n'` starts a new row, and `>` redirection applies.
- `k_rdkey()` reads a key, or the redirected input. `KEYLAT` has a key latched at a frame (`k_frame()`).
- `fopen` with `r`, `w` or `a`, `fread`, `fwrite`, `fputc`, `fputs`, `fprintf`, `fclose`, `remove` and `rename` work on paths in the mounted root. Up to four files can be open at once. `/dev/stdin`, `/dev/stdout`, `/dev/stderr` and `/dev/tty` are files too.
- `fopen` returns `NULL` when it fails; there is no `errno`.

## Where the time goes

`-profile` names a source and prints, when the run ends, the cycles that each function took ([ADR 0176](adr/0176-profile-and-pictures-at-ticks.md)):

```bash
printf 'rails\n' | six -headless -root examples -profile examples/bin/rails.c -cycles 60000000 -screenshot r.png -ticks 600,2000
```

```
      cycles      %   with calls     calls
         171  86.4%          171         3 work
           9   4.5%          123         1 twice
```

The first number is of the function's own code, the third also of all that it calls. `(ROM)` is the kernal, and interrupts. The library's routines have their names in `/lib/mcc`. A program is timed each time it starts under the name of the source, from its first instruction to its return. A wait for a tick counts for the function that waits. `-ticks` writes `r-600.png` and `r-2000.png` beside `r.png`; ticks count from the start of the session, as `-cycles` does. A program built with `-overlay` has its segments together in the row `(elsewhere)`.

## The debugger

`dbx` runs a program and stops it at lines of its source ([ADR 0191](adr/0191-a-debugger-for-c.md)). It takes `.c` and `.asm` files:

```
/$ dbx mcc/structs.c
building mcc/structs.c
(dbx) stop at 25
[1] stop at "structs.c":25
(dbx) run
points 13 24 9 4
origin 1 2
stopped in area at line 25 in "structs.c"
   25  }
(dbx) print *r
*r = {a = {x = 0, y = 0}, b = {x = 5, y = 4}, tag = 114 'r'}
(dbx) where
area(r = $CFEE), line 25 in "structs.c"
main(), line 45 in "structs.c"
```

| Command | What it does |
| --- | --- |
| `run [args]` | Starts the program, from the beginning if it is stopped |
| `stop at 12`, `stop at "file.h":12` | Stops each time before that line, or the next one with code |
| `stop in f` | Stops at the first line of a function |
| `status`, `delete 1` | The stops with their numbers, and one less |
| `cont` | Goes on until a stop or the end |
| `step`, `next` | Run a line. `step` goes into a function that it calls, `next` does not |
| `where` | The calls, the innermost first, with their parameters |
| `print n` | A variable. `*p`, `&n`, `a[i]`, `s.x` and `p->next->x` work too |
| `list`, `list 12`, `list 3,9` | The next ten lines, or these |
| `quit` | Leaves the program and `dbx` |

Ctrl+C stops the program where it is. After a crash the calls and variables can still be seen. The program has the whole memory, and the same files, keys and pace as without `dbx`; its timer stands still at a stop. What it writes to the text screen and what `dbx` prints follow each other. [Visual Studio Code](../editors/vscode/README.md) can do the same in a program's own window.
