# sixfiveohtwo

A MOS NMOS 6502 simulator with an Apple IIe–style hex monitor. You deposit bytes into a 64KiB address space, inspect memory and registers, and GO until RTS, BRK, or an unimplemented opcode.

Legal documented NMOS opcodes are implemented. It is not a 65C02 and it does not execute undocumented encodings. Decimal mode (`SED`) follows NMOS ADC and SBC behavior, including its N, V, and Z quirks. Instruction cycle costs follow the MOS 6502 tables as published at [masswerk](https://www.masswerk.at/6502/6502_instruction_set.html).

## Install on macOS

On a Mac with Apple silicon (macOS 11 or later), open `six-<version>-arm64.dmg`, if a [release](https://github.com/codemonkeyking/sixfiveohtwo/releases) has one, or build it with `make dmg`. Drag `six` to Applications and open it: it boots the [OS shell](#os-shell), and nothing else has to be installed.

The app is not notarized by Apple, so macOS blocks a downloaded copy the first time. Close that message, open System Settings > Privacy & Security, scroll down to the line about `six`, and choose Open Anyway. A copy that you built yourself is not blocked.

The shell's `/` is the folder `six` in your Documents. The first start makes it and copies the examples there. If a folder of that name is there already, macOS asks whether the app may use Documents. A newer version updates the ones you have not changed, and leaves your changes, your own files and what you deleted. If iCloud syncs your Documents, it syncs this folder too. [docs/os.md](docs/os.md#the-macos-app) has the details ([ADR 0150](docs/adr/0150-an-app-for-macos.md)).

### Uninstall

1. Quit `six`. To clear its entries in Privacy & Security too, run `tccutil reset All io.github.codemonkeyking.six` in Terminal while the app is still installed.
2. Move `six` from Applications to the Trash.
3. In Finder, choose Go > Go to Folder, enter `~/Library/Application Support`, and move the folder `six` there to the Trash. It records which files the app installed.
4. Move the folder `six` in your Documents to the Trash, but only if you want nothing in it: it also holds every file that you made or changed in the shell.

The app installs no background services. If you keep the folder in Documents and install the app again, it leaves the files that you changed alone.

## Run

Needs [mise](https://mise.jdx.dev/) for Rust 1.100.1 (`mise.toml`), and on Linux the headers of ALSA (`libasound2-dev`).

```sh
mise exec -- cargo build --release   # makes target/release/six
alias six="$PWD/target/release/six"
six
six -h
six examples/hello-world.asm
six -hz 1000 examples/hello-world.asm
six examples/ttt.asm
six examples/wheel.asm
six examples/life.asm
six -root examples
six -headless -screenshot hello.png examples/hello-world.asm
six -headless -cycles 2000000 -screenshot life.png examples/life.asm
echo xmas | six -headless -root examples -cycles 720000000 -video xmas.mp4
```

`make hello`, `make run` and others (`make help`) build and run in one step.

`six` was called `go65` before. Set `SIX_*` variables in place of `GO65_*`, include `<six.h>` in place of `<go65.h>`, and delete `go65` in your cache directory if you want the space ([ADR 0143](docs/adr/0143-name-the-runner-six.md)).

`six` with no files creates the computer and launches the resident monitor at `$F000`. `-h` or `-help` prints usage. One or more `.asm` files are assembled into memory, executed from the first origin, then the process exits. On a graphical session a text window shows colored glyph RAM (from color RAM and the palette) and feeds RDKEY from window keys; without a window the display device paints ANSI on the TTY and keys come from stdin. File-run TTYs use raw input for single keys but keep interrupt processing, so Ctrl+C in that terminal still kills the process. `-hz` sets CPU cycles per second (default 1,023,000). `-root dir` boots the OS shell instead of the monitor, with `dir` mounted as `/` (see [OS shell](#os-shell)); it cannot be combined with `.asm` files. With no files the monitor runs in the text window when one can open (keys from the window, output on its 80×24 page); otherwise typed bytes go to RDKEY, the ROM prints `*`, and on a TTY the host also prints `6502 monitor`.

`-headless` (or `SIX_NO_WINDOW`) never opens a window. A headless `.asm` run paints the terminal when stdin and stdout are both terminals, and otherwise prints the final text page as plain text; the monitor and shell stream their output as usual, so `echo '800.80F' | six -headless` works. `-screenshot file.png` writes the screen, text or bitmap, when the run or session ends. `-ticks 60,300` with it also writes `file-60.png` and `file-300.png` at those ticks of 17,050 cycles. `-profile prog.c` (or `.asm`) prints the cycles of each function when the run ends ([docs/c.md](docs/c.md#where-the-time-goes)). `-wav file.wav` records the sound of any run; a window run also plays it, and the monitor and shell beep once when they boot. `-nobeep` boots them without that beep, so a recording starts in silence. `-root` in a window shows a startup screen first, until a key or for 5 seconds; `-nosplash` leaves it out ([ADR 0129](docs/adr/0129-startup-screen.md)). `-cycles n` ends a `.asm` run or a `-root` session after about n CPU cycles, for programs that never stop. Piped input to a `.asm` run drops Return and line feed.

`-debug :4711` with `-root` lets an editor on this computer, such as Visual Studio Code, debug the C and assembly programs of the shell ([editors/vscode/README.md](editors/vscode/README.md), [ADR 0192](docs/adr/0192-an-editor-debugs-a-program.md)); `make debug` starts it so.

`-serial host:port` attaches the machine's serial port to a TCP address, and `-serial :port` lets a program on this computer call it, as with `nc 127.0.0.1 6551` ([ADR 0160](docs/adr/0160-serial-port.md)). Then `term` talks over the line, and `/dev/serial` is a file. Without this option and the next one nothing in the machine reaches the network.

`-dcc /dev/cu.usbmodem...` attaches the DCC port to a model railroad through a USB interface to LocoNet, such as the Digitrax PR4. `-dcc host:port` or `-dcc :port` takes the packets of the track instead, as lines of text such as `81 F8 79` ([ADR 0201](docs/adr/0201-a-port-to-a-model-railroad.md)). Then `tower` shows the railroad and answers with rules.

`-video file.mp4` records any run with its picture and sound in step, at 1280×800 and 60 frames a second ([ADR 0117](docs/adr/0117-record-video-with-ffmpeg.md)). It needs `ffmpeg`, which `mise install` provides. The video follows CPU cycles, so time spent waiting for a key is left out, and a headless recording of piped input runs faster than real time. In a `-root` session with `-cycles`, the end of piped input does not stop a program that ends on any key, so the `xmas` line above records the whole show of about eleven and a half minutes, from curtain to curtain. Its songs come in a different order each time, because it shuffles them by the real-time clock. Give a program that never ends a `-cycles` bound; Ctrl+C in the terminal ends a file run without a video.

## Monitor

| Command | What it does |
| --- | --- |
| `800` | Examine one address |
| `800.80F` | Dump a range |
| `800: A9 42 60` | Deposit bytes (does not run them) |
| `1/400.44F`, `2/10`, `3/0: 0F` | Dump, examine, or deposit in aux bank 1 (text), 2 (hires page 1), or 3 (hires page 2); `0/` is main memory |
| `800: LDA #01` | Assemble one instruction in ROM (hex operands; optional `$`; `A` is the accumulator); stays at the next address until an empty line |
| `R` | Print A, N, Z, PC, and cycle total |
| `CLS` | Clear the screen in the monitor color, back to text mode, then print the registers and the prompt |
| `G 800` or `800G` | Run from that address |
| `D 800` or `D 800.80F` | List instructions at an address or range, with the names of the program that `mon` loaded |
| `BP 812` | Stop there, or no longer if it stopped there before; `BP` lists up to 8 breakpoints |
| `S` or `S 800` | Run one instruction, and show the registers and the next one; `N` runs a whole call |
| `G` | Go on after a stop |
| `@main` | The address of a name, anywhere an address goes: `BP @main`, `D @loop.@done` |
| `X` or `Q` | Quit (back to the OS shell when entered with its `mon`) |

GO returns to the `*` prompt on RTS (as if the call had returned), a breakpoint, BRK, an unknown opcode, or 1,048,576 instructions. After a stop that is not an unknown opcode, `G`, `S` and `N` go on ([docs/testing.md](docs/testing.md#the-debugger)). Ctrl+C at the `*` prompt ends the session.

## OS shell

`six -root dir` (or `make run`, which mounts `examples/`) boots a small Linux-style shell in ROM at `$D900`. The host directory `dir` is mounted as `/`; no path, `..` or symlink reaches outside it. The prompt shows the current directory, as in `/bin$ `.

| Command | What it does |
| --- | --- |
| `cd [dir]` | Change directory (`/` with no argument) |
| `mkdir dir` | Make a directory |
| `ls [-al] [path...]` | List names in columns (directories end in `/`); `-l` adds the type and size, a name a line; `-a` shows names that start with `.` too |
| `cat [file...]` | Print files; with none, copy typed lines (until Ctrl+D) or redirected input |
| `rm file...` | Remove files |
| `more [file]` | Page a file or standard input: Space, Return, `q` |
| `cmd < in > out`, `cmd >> log`, `a \| b` | Redirect any command's input and output, or append; pipe one command into the next |
| `NAME=value`, `$NAME` | Set a variable, and use it anywhere in a line |
| `sh file [arg...]` | Run the lines of a file, with `#` comments; `$1` to `$9`, `$#` and `$*` are its arguments |
| `$?`, `$_` | The exit status of the last command, and its last word |
| Tab; Up, Down; Left, Right, Home, End | Complete a name or show the choices; bring back earlier lines; move in the line |
| `mon [path]` | Enter the hex monitor; its `X` or `Q` comes back to the shell. With a path, first load that `.asm` or binary and print its load address (then `G` it in the monitor) |
| `exit` | End the session |
| a path, e.g. `./hello.asm` or `./hello.c` | Run that file: `.asm` is assembled at its origin, `.c` is built by `cpp`, `mcc` and `asm` ([docs/c.md](docs/c.md)), anything else is a binary whose first two bytes are its load address |
| anything else | Run `/bin/<name>` (by the same extension rule), else `/bin/<name>.asm`, else `/bin/<name>.c` |

`/bin` programs load at `$0A00`, get the rest of the command line at `ARGPTR` (`$AE`), and return to the shell with RTS. They call the OS through the syscall jump table at `$D900` (`include/os.asm`). `examples/bin` holds `echo`, `sleep`, `play`, `splash`, `vi`, `mcc.c`, `cecho.c`, `cplot.c`, `snake.c`, `quarry.c`, `chess.c`, `sudoku.c`, `tower.c`, `swarm.c`, and `clock.c`. See [docs/os.md](docs/os.md).

C programs are built inside the machine, by programs in `/bin` that are written in C themselves ([ADR 0159](docs/adr/0159-no-more-cc65.md)). `#include <six.h>` reaches the kernal and the memory manager, and `printf`/`fopen` work on the mounted root. See [docs/c.md](docs/c.md) and [docs/six-h.md](docs/six-h.md).

`mcc file.c` is a small C compiler that runs inside the machine and writes `file.asm`; run it with `./file.asm`. A source with macros, `#if` or quoted includes goes through `cpp file.c > file.i` first, then `mcc file.i`. It handles most of C's operators and statements, `int`, `unsigned` and `long`, pointers, arrays, `struct`, `union`, `enum`, `typedef`, globals and `<stdio.h>`. `asm file.asm` is an assembler written in mini-C: it writes the load image `file` (the origin, then the bytes), so `asm bin/cpp.asm` makes `cpp` run without the host assembler. See [docs/mini-c.md](docs/mini-c.md#the-assembler).

### vi

`vi path` (`examples/bin/vi.asm`) edits a text file of up to 32 KiB. In the window it draws on the text page; in a terminal session the terminal switches to the 80×24 text page until you leave. The file is held in aux bank 3 (hires page 2), so main RAM `$2000`–`$9FFF` is left alone. A missing file opens as `[new]` and is created on the first write. The monitor has no editor command.

| Keys | What they do |
| --- | --- |
| `h` `j` `k` `l` or arrows | Move left, down, up, right |
| `0` / `$` | Start / end of the line |
| `w` / `b` / `e` | Next word / start of this or the previous word / end of the word |
| `f` / `t`, then a character | To / just before the next such character of the line |
| `%` | From a bracket `( ) [ ] { }` to its partner |
| `gg` / `G` / `:N` / `:$` | First line / last line / line N / last line |
| `Ctrl-F` / `Ctrl-B` or PageDown / PageUp | Page forward / back (21 lines) |
| `H` / `L` | Top / bottom row of the screen |
| Click, wheel | Place the cursor / scroll, in the window |
| `i` `a` `I` `A` `o` `O` | Insert before, after, at line start, at line end, on a new line below, above |
| `R` / `r` | Replace mode (overwrite as you type) / replace one character |
| Insert | Switch between insert and replace while editing; like `i` in normal mode |
| Esc | Back to normal mode (from insert or replace mode or the `:` line) |
| `x` / `dd` | Delete the character / the line (the line goes to the register) |
| `d` / `c` / `y`, then a motion | Delete / change / copy up to there, through the register: `dw`, `ct)`, `y%`, `d/end`. `j` `k` `G` `gg` `H` `L` take whole lines |
| `D` | Delete to the end of the line, as `d$` |
| `.` | Repeat the last change with its typed text; a count replaces the old one |
| `cw` / `c$` or `C` / `cc` | The same for the word without the blanks after it / to the end of the line / the whole line, and go on in insert mode |
| `J` | Join the next line to this one |
| `u` | Undo the last change; again, redo it |
| `/text` `?text` / `n` `N` | Find text forward or back, around the ends / the next match, the other way |
| `yy` or `Y` | Copy the line |
| `p` / `P` | Put lines below / above the line, or characters after / before the cursor |
| Count, e.g. `3yy` `2dd` `10j` `25G` `d3w` | Repeat a motion, `x`, `p`, `P`, `n` or `N`; count lines for `yy` `Y` `dd` `cc` `J`; `NG` goes to line N |
| `:s/old/new/` / `:%s/old/new/` | Replace the first `old` in the line / in each line; with `g` at the end, all of them. Any punctuation can stand for `/` |
| `:w` / `:w path` | Write the file (LF line ends) / write to another path |
| `:q` / `:q!` / `:wq` | Quit (refused with unsaved changes) / quit without writing / write and quit |

Bytes outside printable ASCII show as `.` and are written back unchanged. Search and replace take text as it is, without patterns, and undo goes back one change ([ADR 0146](docs/adr/0146-vi-search-replace-undo.md)). `.` repeats a change of up to 254 keys ([ADR 0155](docs/adr/0155-vi-operators-and-repeat.md)). The register keeps its first 255 bytes, and columns past 255 are not reachable.

## Memory

64KiB main plus three 64KiB aux banks ([ADR 0067](docs/adr/0067-aux-video-banks.md)). Bank 1 is the text bank: glyphs `$0400`–`$0B7F`, fg/bg indices `$0B80`–`$12FF`, 256×RGBA `$1300`–`$16FF`, 32 sprites `$2000`–`$2FFF`, 64 turned pictures `$3000`–`$77FF`. Banks 2 and 3 are hires pages 1 and 2 (320×200 8 bpp; PAGE2 picks the shown one, which the display blends over the other by palette alpha, [ADR 0070](docs/adr/0070-bitmap-alpha-blend.md)). OS RAM `$0400`–`$07FF`. Programs load at `$0A00` and may use `$0A00`–`$CFFF`; `$2000`–`$9FFF` doubles as the RAMRD/RAMWRT window onto the bank `BANKSEL` (`$0870`) names. I/O page (soft switches, `BANKSEL`, memory manager `$0880`–`$088B`) `$0800`–`$09FF`. ROM `$D000`–`$FFFF`: stores there are ignored, and `six` and the shell refuse files that write `$D000`–`$FFFF`. Monitor extension (D listing, one-line assembler, CLS) from `$D000`. OS shell and syscalls `$D900`–`$EFFF`. Monitor `$F000`–`$F7FF`. Kernal shapes `$E3F1`–`$E3FD` (OVAL, RECT, FRECT, POLY, FPOLY; [ADR 0118](docs/adr/0118-hires-shapes.md)) and sprites `$EDF1`–`$EDFD` (TRNDRAW, SPRTURN, SPRPUT, SPRPLOT, SPRDRAW; [ADR 0119](docs/adr/0119-packed-sprites.md), [ADR 0120](docs/adr/0120-turned-sprites.md)). Kernal `$F800`–`$FFF2` (FOVAL `$FF00`, UMUL `$FFB0`, SMUL `$FFB3`, UDIV `$FFB6`, SDIV `$FFB9`, USQRT `$FFBC`, TEXT `$FFC0`, GRAPH `$FFC3`, BCLS `$FFC6`, HPLOT `$FFC9`, HLINE `$FFCC`, WRAP `$FFCF`, CHROUT `$FFD2`, RSCROLL `$FFD5`, SETCOL `$FFD8`, GETCOL `$FFDB`, SETPAL `$FFDE`, GETPAL `$FFE1`, RND `$FFE4`, RDKEY `$FD0C`, CLS `$FFE7`, SCROLL `$FFEA`, PLOT `$FFED`, BCOPY `$FFF0`). The kernal reaches the banks through the memory manager. Line buffer `$0200`. Key latch `$27`. Map: [docs/memory-map.md](docs/memory-map.md). Routines: [docs/kernal.md](docs/kernal.md).

```
$0000 ZP  $0100 stack  $0200 line  $0400 OS  $0800 I/O  $0A00 programs  $2000 window  $A000 programs  $D000 ROM  $F000 monitor  $F800 kernal
aux bank 1 text ($0400 glyphs  $0B80 indices  $1300 RGBA)  bank 2 hires 1  bank 3 hires 2
```

```mermaid
flowchart LR
  zp["$0000 ZP"] --> st["$0100 stack"] --> line["$0200 line"] --> os["$0400 OS"] --> io["$0800 I/O"] --> load["$0A00 programs"] --> win["$2000 window"] --> high["$A000 programs"] --> rom["$D000 ROM"] --> mon["$F000 monitor"] --> kern["$F800 kernal"]
  win -. "BANKSEL" .-> banks["aux banks: 1 text, 2 hires 1, 3 hires 2"]
```

## Layout

| Path | Role |
| --- | --- |
| `Makefile` | `make help` — tests, lint, monitor, examples |
| `crates/six` | Launch: creates the computer and starts `$F000` |
| `crates/cpu` | Public processor (tests use the crate, not its opcode families) |
| `crates/dcc` | Packets of Digital Command Control for model railroads, read and built; knows nothing of the machine |
| `crates/loconet` | Messages of LocoNet, the bus of some model railroads, read and built; knows nothing of the machine |
| `crates/cpu/src/{registers,flags,branches,math,control}.rs` | Opcode families |
| `crates/monitor` | Host adapter for the resident monitor |
| `crates/computer` | Machine: CPU, kernal, monitor ROM, aux banks, memory manager, default text bank palette |
| `crates/assemble` | Two-pass host assembler; `.include "path"` relative to the including file; `GO` / `GO addr` runs after encode |
| `crates/load` | Load assembly into a computer and GO from its origin (default `$0A00`) |
| `crates/text` | Text bank glyphs `$0400`–`$0B7F`, color indices `$0B80`–`$12FF`, RGBA palette `$1300`–`$133F` |
| `crates/display` | Text page and bitmap as cells, images and ANSI |
| `crates/serial` | The serial line over TCP, or to a serial device |
| `crates/window` | The text window: draws the page or the bitmap, gives keys to RDKEY, and has the icon ([ADR 0149](docs/adr/0149-icon-on-the-dock-tile.md)) |
| `crates/sound`, `crates/speaker` | The sound device, and its output |
| `crates/movie` | Records runs with ffmpeg |
| `crates/rom` | Embeds `kernal.asm`, `monitor.asm`, `shell.asm`, and `monext.asm` for `crates/computer` |
| `include/kernal.asm` | Documented jump-table and zero-page `=` names for programs; `.include` from `examples/` |
| `rom/kernal.asm` | FOVAL `$FF00`, UMUL `$FFB0`, UDIV `$FFB6`, USQRT `$FFBC`, TEXT `$FFC0`, GRAPH `$FFC3`, BCLS `$FFC6`, HPLOT `$FFC9`, HLINE `$FFCC`, WRAP `$FFCF`, CHROUT `$FFD2`, … PLOT `$FFED` |
| `rom/monitor.asm` | Resident hex monitor at `$F000` |
| `rom/shell.asm` | OS shell at `$D900`: syscall jump table, prompt, built-ins, `/bin` dispatch |
| `crates/osfs` | Host side of the OS: the mounted root, current directory, file handles, `/bin` loading |
| `include/os.asm` | Syscall, zero-page, and error-code `=` names for `/bin` programs |
| `examples/bin/vi.asm` | vi-style editor run from the shell as `vi path` |
| `examples/bin/ls.asm`, `cat`, `more`, `rm`, `mv`, `mkdir`, `clear`, `cp`, `head`, `wc`, `grep` | The commands of the shell; `examples/lib/bin/tool.asm` has what they share ([docs/os.md](docs/os.md#commands)) |
| `examples/bin/echo.asm` | Prints its arguments (`echo one two`) |
| `examples/bin/sleep.asm` | Waits `n` seconds on the interval timer (`sleep 2`) |
| `examples/bin/play.asm` | Plays a `.wav` or MP3 file until its end or a key (`play tone.wav`); `-wav` makes a `.wav` |
| `examples/ticks.asm` | Counts 1 to 5 seconds with a timer interrupt |
| `examples/bin/splash.asm` | The startup screen: a neon grid and a glowing title that fade in, after the first page of the status deck |
| `examples/beep.asm` | Plays three notes on the sound device |
| `examples/bin/carols.c`, `xmas.c`, `carols.h`, `whistle.mp3`, `examples/lib/carols/`, `examples/lib/xmas/` | Twenty Christmas songs for organ, in three parts and random order (`carols`), and a decorated hires tree between Mt. St. Helens and Mt. Hood, under a slowly turning sky, with a train of presents that slowly pulls in to a minute of a recorded steam train and blows steam with its whistle, then drives round to the songs while Santa flies past now and then and takes the train himself for the last song, between a curtain that opens and one that closes (`xmas`; `xmas -n 3` plays three of the songs); `carols.h` is the player, and the songs are in `lib/carols/songs`, made from `songs.asm`; `xmas` loads its scene from `lib/xmas/scene`, which `scene.c` draws |
| `examples/bin/abc.c` | Turns abc notation into tables of notes for `<tune.h>`, the player of tunes ([docs/tune-h.md](docs/tune-h.md)) |
| `examples/bin/lunar.c`, `examples/lib/lunar/` | A card for the next Lunar New Year, or for that of a year from 2026 to 2060 (`lunar 2030`): doors that open on the animal of the year cut from gold paper, couplets, lanterns, fireworks and a dragon dance, to five traditional Chinese tunes |
| `examples/test/`, `examples/lib/test/`, `examples/bin/tdd.c` | Tests of the C and assembly programs in their own language, the two small frameworks for them, and what runs them: `make tdd`, or `make coverage` to see which lines they reach ([docs/testing.md](docs/testing.md)) |
| `examples/bin/rails.c`, `examples/lib/rails/` | Lakes & Tidewater, a railroad game for one to four people and computers: draw track over a map of the northeastern United States, bring goods to where contracts pay for them, and trade shares |
| `examples/bin/mcc`, `mcg65`, `cpp`, `asm`, `cc`, `run`, `make` | The tools that build C and assembly in the machine, as images that `make tools` builds from their own sources |
| `examples/lib/mcc/` | The C library, packed from `examples/src/lib/` by `make tools`: startup, `stdio.h`, `string.h`, `stdlib.h`, and `six.h` for the kernal and the hardware |
| `examples/bin/dbx.c`, `crates/debug` | A debugger for C and assembly with stops, steps, calls and variables ([docs/c.md](docs/c.md#the-debugger)), and what it knows about a program |
| `crates/dap`, `editors/vscode/` | Lets Visual Studio Code debug a program in the window: `six -debug` ([editors/vscode/README.md](editors/vscode/README.md)) |
| `crates/cc` | Builds a C source out of sight, with the root's tools in a second machine |
| `crates/bundle`, `scripts/dmg.sh` | Prepare the macOS app and make its disk image (`make dmg`) |
| `examples/hello.c` | `puts("HELLO")` from the shell as `./hello.c` |
| `examples/bin/sort.c`, `diff.c` | Commands in C: lines in order, and what changed between two files ([docs/os.md](docs/os.md#commands)) |
| `examples/bin/cecho.c`, `cplot.c`, `snake.c`, `clock.c` | C argv demo; hires XOR pattern until a key; text-mode snake game (arrows or WASD, Esc quits); hires analog clock with a digital date and time (any key quits) |
| `examples/bin/quarry.c` | Stones of four blocks fall into a pit, and full rows go away: a text-mode game with ten levels and a list of best scores (arrows or WASD, space drops, P pauses, Esc quits) |
| `examples/bin/chess.c`, `examples/lib/chess/` | Chess against the machine with all rules and six levels: `chess` on a hires board (arrows and Return, or the mouse), `chess -t` on the text page (moves typed as `e2e4`) |
| `examples/bin/sudoku.c`, `examples/lib/sudoku/` | Sudoku in three grades with candidates, and hints that say why: arrows or the mouse and digits, H for a hint, S to have it solved; `sudoku file` takes a puzzle of 81 cells from a file |
| `examples/bin/realms.c`, `examples/lib/realms/` | A game of nations: lead humans, elves, dwarves or orcs against three realms of the machine, with farms, mines, towns and armies, for 100 seasons (the keys of vi; `?` shows them, `:w` saves) |
| `examples/bin/ages.c`, `examples/lib/ages/` | A game of cities and discoveries: settle an unknown land on a hires map, build, learn from archery to the steam engine, make roads and fields, and compete with three peoples that the machine leads (the keys of vi; `?` shows them, `:w` saves) |
| `examples/bin/tower.c`, `examples/lib/tower/` | Rules for a model railroad behind `six -dcc`: turnouts, track power and a stop of all engines; it sends only with `-s` ([docs/c.md](docs/c.md#a-model-railroad)) |
| `examples/bin/swarm.c` | Shoot down a swarm of aliens: a hires game drawn with sprites (hold an arrow to fly, or in a terminal A/D steer and S stops; space fires, Esc quits) |
| `docs/c.md`, `docs/six-h.md`, `docs/mini-c.md` | C: building and running, the kernal from C, and the language |
| `rom/monext.asm` | Monitor extension at `$D000`: opcode tables, D listing, one-line assembler, CLS |
| `examples/lorem.asm` | Lorem Ipsum at `$0A00`; JSRs CHROUT, then RDKEY (`make lorem`) |
| `examples/scroll.asm` | Numbered rows, SCROLL, then RDKEY (`make scroll`) |
| `examples/rscroll.asm` | Numbered rows, RSCROLL, then RDKEY (`make rscroll`) |
| `examples/hello-world.asm` | Lorem fill, then `Hello, World!`, then RDKEY (`make hello`) |
| `examples/wheel.asm` | Solid slot 0, SETPAL violet-to-red spectrum until a key (`make wheel`) |
| `examples/life.asm` | Conway Life on a 50×23 board (exit banner on row 0), Gosper glider gun of `O`, fg health, 26-column rules panel, until a key (`make life`) |
| `examples/dots.asm` | GRAPH/BCLS/HPLOT 8 bpp dots on hires page 1, then RDKEY (`make dots`) |
| `examples/shapes.asm` | Circles, ovals, rectangles and a star, filled and outlined (`make shapes`) |
| `examples/sprites.asm` | Fish and jellyfish sprites over a background, recolored, flipped and clipped (`make sprites`) |
| `examples/paint.asm` | Draw with the mouse in sixteen colors; C wipes the page, another key ends it (`make paint`) |
| `examples/spin.asm` | A ship sprite rendered at 16 headings turns as it flies past a planet (`make spin`) |
| `examples/mandel.asm` | Mandelbrot set on 320×200 8 bpp hires page 1, dim palette, HLINE per row (`make mandel`) |
| `examples/orbits.asm` | Sun plus Earth through Neptune at Voyager 2 launch (1977-08-20) on a square-root distance scale; Voyager 2 flies by the Sun's gravity with gravity assists at Jupiter, Saturn, Uranus and Neptune, leaving a green trail; one Earth year is about 1 minute (`make orbits`) |
| `examples/ttt.asm` | Tic-tac-toe (`make ttt`) |
| `docs/memory-map.md` | 64KiB map and text-page cell layout |
| `docs/processors.md`, `crates/compare` | The same programs on the 6502, 65C02, 68000 and 68030: cycles, time and bytes (`make compare`) |
| `docs/kernal.md` | JSR table, zero page, and clobbers for kernal text I/O |
| `crates/examples` | Tests of the C examples |
| `features/`, `crates/features` | Gherkin scenarios, and what runs them (`make bdd`) |
| `docs/adr/` | Architecture decisions |

## Tests

```sh
make help
mise exec -- make test
mise exec -- make lint
mise exec -- make bdd
make specs                # needs the OpenSpec CLI, 2.3.0
mise exec -- make check   # all four at once
```

`make tools` builds what is committed as an image: the ROM (`rom/rom.bin`, [ADR 0161](docs/adr/0161-prebuilt-rom-image.md)) and the C tools in `examples/bin` ([ADR 0159](docs/adr/0159-no-more-cc65.md)). Run it after an edit in `rom/`, in `examples/src/` or in `examples/lib/mcc/`, or of one of those tools; a test fails until you do.

`make test` runs the tests in `crates/` with a floor of 90% of lines covered, and those of the C examples. `make lint` checks the format and runs clippy. `make bdd` runs the Gherkin scenarios under `features/`, and the c-testsuite once `make c-testsuite-fetch` has fetched it. `make specs` checks the specs in `openspec/` ([ADR 0199](docs/adr/0199-a-strict-check-of-the-specs.md)). `make functional` fetches Klaus Dormann's functional tests and runs the processor against them.

## License

MIT, see [LICENSE](LICENSE). Credits for outside material are in [NOTICE](NOTICE).
