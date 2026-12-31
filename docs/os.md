# OS shell and syscalls

`six -root dir` mounts the host directory `dir` as `/` and boots the OS instead of the monitor: the syscalls are ROM at `$D900` ([ADR 0065](adr/0065-lightweight-os.md)) and the shell is `/bin/sh`, loaded at `$BB00` ([ADR 0110](adr/0110-shell-in-bin.md)). `make run` mounts `examples/`. The host reaches the root only through a handle on the root directory, so no path, `..`, or symlink leaves it. The current directory is kept by the host. With `-cycles n` a session ends after about n CPU cycles, and until then the end of piped input does not interrupt a program ([ADR 0117](adr/0117-record-video-with-ffmpeg.md)).

## Shell

The prompt is the current directory and `$ `, as in `/$ ` or `/bin$ `. A line holds up to 254 characters and is split on spaces outside [quotes](#quotes).

### Typing a line

| Key | What it does |
| --- | --- |
| Left, Right, Home, End | Move in the line; in the window also Ctrl+A and Ctrl+E. Typed characters go in at the cursor, Backspace removes the one before it |
| Up, Down | Bring back the last eight lines, of up to 127 characters each, and go forward again |
| Tab | Complete the word left of the cursor: a built-in or a program of `/bin` as the first word, else a file. A space or `/` follows a name that is the only match. When nothing can be added, the choices are listed |

In lines typed to `cat`, the keys work too, but Tab inserts spaces and there is no history ([ADR 0145](adr/0145-shell-comforts.md)). In a terminal, moving back over the edge of the row does not show right.

### Commands

`cd`, `mon`, `sh` and `exit` are built in. All others are programs of `/bin` ([ADR 0151](adr/0151-commands-in-bin.md)), so a root needs their sources or images there, as `examples/bin` has: with `sh.asm` alone, `ls` is `command not found`. A root's own `/bin/ls` replaces `ls`. The host assembles `ls`, `cat`, `more`, `rm`, `mv`, `mkdir`, `clear`, `cp`, `head`, `wc` and `grep` also in native mode, so they keep their pipes and redirects. A command that reports an error leaves an exit status that is not 0, which drops queued lines.

| Command | What it does | Errors |
| --- | --- | --- |
| `cd [dir]` | Change directory; no argument goes to `/` | `cd: dir: No such file or directory`, `Not a directory` |
| `mkdir dir` | Make one directory | `mkdir: dir: File exists`, `No such file or directory`, `missing operand` |
| `ls [-al] [path...]` | List a directory in name order, in columns on the screen, or name one file. Directories end in `/`. With several paths, the files come first, then each directory under its name. Names that start with `.` show only with `-a`, or when given as a path | `ls: path: No such file or directory` |
| `cat [file...]` | Print each file; a missing one is reported and skipped. With no file, copy standard input: typed lines until Ctrl+D on an empty line, or the redirected input | `cat: file: No such file or directory`, `Is a directory` |
| `rm file...` | Remove each file; a failure is reported and the rest go on | `rm: file: No such file or directory`, `Is a directory`, `missing operand` |
| `mv src dst` | Move `src` to `dst`, or into `dst` when it is a directory; a file at `dst` is replaced | `mv: src: No such file or directory`, `Permission denied`, `missing operand`, `too many operands` |
| `more [file...]` | Print the files, or standard input, pausing with `--More--` after 23 rows: Space shows a page, Return one row, `q` quits. No pauses when output is redirected | `more: file: No such file or directory` |
| `cp src dst`, `cp src... dir` | Copy a file to `dst`, or files into a directory, byte for byte; a file at the destination is replaced. The copy is written to `.cp~` beside it and renamed, so a copy that fails leaves the old file | `cp: src: No such file or directory`, `Is a directory`, `cp: dst: Not a directory`, `missing operand` |
| `head [-n count] [file...]` | Print the first 10 lines, or `count` (0–65535), of each file or of standard input. Several files get a line `==> file <==` each | `usage: head [-n count] [file...]` |
| `wc [-lwc] [file...]` | Count lines, words and bytes of each file or of standard input, and a `total` of several files. Options choose the counts | `usage: wc [-lwc] [file...]` |
| `sort [-nru] [file...]` | The lines of all files, or of standard input, in order: byte by byte, or with `-n` by the whole number that a line starts with. `-r` turns the order, `-u` prints one of the lines that are the same. All lines have to fit in memory, some 36 KB | `sort: x: cannot read`, `sort: x: too large` |
| `diff [-q] old new` | What to change in `old` to get `new`: `3c3`, `5d4` or `7a8,9`, then lines with `<` and `>`. `-q` only says that they differ. Each file has up to 64 KB and some 2,700 lines. The status is 0 when they are the same, 1 when not and 2 after an error | `diff: x: cannot read`, `diff: files are too large` |
| `grep [-inv] text [file...]` | Print the lines that hold `text`, in files or in standard input. The text is one word without special characters, but the shell expands `*` and `?` in it. `-i` ignores case, `-n` prints line numbers, `-v` prints the other lines. Lines over 4,096 bytes are searched in pieces. The exit status is 0, 1 when no line was printed, or 2 after an error | `usage: grep [-inv] text [file...]` |
| `clear` | Blank the screen and restore the boot colors; nothing when output is redirected | |
| `mon [path]` | Jump to the hex monitor at `$F000`; its `X` or `Q` comes back to the prompt. With a path, first load that file (`.asm` assembled, else a binary with its load address) and print `$XXXX`, without running it. `ls` and the other programs load at `$0A00`, so to see what a program left there, enter `mon` before any of them. A source brings its names for [the debugger](testing.md#the-debugger) | `mon: path: No such file or directory`, loader errors |
| `sh file [arg...]` | Run the lines of a file with these arguments, see [Scripts](#scripts) | `sh: file: No such file or directory`, `Is a directory`, `Too many open files` (over four deep), `missing operand` |
| `exit` | End the session, or the script it is in | |
| `sleep n` | `/bin/sleep`: wait `n` seconds (0–255) on the interval timer; keys typed meanwhile wait for the shell ([ADR 0113](adr/0113-interval-timer-and-irq.md)) | `usage: sleep seconds` |
| `play file` | `/bin/play`: play a PCM `.wav` file (8 or 16 bits, mono or stereo, 4,000 to 44,100 Hz) or an MP3 file (16,000 to 48,000 Hz) to its end; any key stops it ([ADR 0122](adr/0122-play-wav-files.md), [ADR 0126](adr/0126-play-mp3-files.md)) | `usage: play file`, `play: file.wav: No such file or directory`, `Is a directory`, `Not a WAV or MP3 file that can be played` |
| `term [-e]` | `/bin/term`: talk over the serial line. Shows what comes in and sends what is typed, Return as LF, until Ctrl+D or until the other side hangs up; `-e` also shows what is typed ([ADR 0160](adr/0160-serial-port.md)) | `term: no serial line; start six with -serial`, `usage: term [-e]` |
| `tdd [file...]` | `/bin/tdd`: run tests in C and assembly and sum up; without files, `*_test.c` and `*_test.asm` here and in `test/` ([testing.md](testing.md)) | `tdd: no tests here`, `cannot write here` |
| `dbx file` | `/bin/dbx`: run a `.c` or `.asm` file under a debugger: stop at lines, step, and see calls and variables ([c.md](c.md#the-debugger), [ADR 0191](adr/0191-a-debugger-for-c.md)) | `usage: dbx file.c\|file.asm`, `x.c: no such file`, `not a .c or .asm file`, errors of the build |
| `splash` | `/bin/splash`: the startup screen, until a key or for 5 seconds. A window boot runs it first unless `-nosplash` is given ([ADR 0129](adr/0129-startup-screen.md)) | |
| a path, e.g. `./hi.asm` | Run that file | `path: No such file or directory`, `Is a directory`, loader errors |
| other | Run `/bin/<name>` | `name: command not found`, loader errors |

### Wildcards

`*` stands for any run of characters and `?` for one. A word with either in its last path part becomes the names that match, in name order, before the line runs ([ADR 0128](adr/0128-shell-wildcards.md)): `ls *.asm`, `rm src/*.o`, `cat a?.txt | more`. This works for built-ins, programs and queued lines.

- A pattern that matches nothing stays as typed, so `rm *.o` prints `rm: *.o: No such file or directory`.
- Names that start with `.` need a pattern that does too. A name with a space is one word.
- If the names do not fit the 254 characters of a line, the shell prints `too many arguments` and runs nothing.
- A path after `<` or `>` takes no wildcard: `misplaced wildcard`.
- In quotes they are text. `mv` still moves one file.

### Variables

`NAME=value`, alone on a line, sets a variable, and `NAME=` removes it. `$NAME` anywhere in a line becomes the value, or nothing when there is none, before wildcards and redirects are read. A name has letters, digits and `_` and does not start with a digit; a `$` before anything else stays, except in the special parameters below. A value is one word, which holds spaces if it is quoted: after `F='a b'`, `cat $F` reads the file `a b`. All of them share 254 bytes (`no room for variables`) and last until the machine starts again. They are not passed to programs.

```
/$ D=/lib/mcc
/$ ls $D/*.h
```

### Quotes

Between `'` and `'` every character is text. Between `"` and `"` that is so for all but `$`, whose value then holds no wildcards ([ADR 0156](adr/0156-quotes-and-lists.md)). Quotes can stand inside a word, one kind protects the other, and a quote without its partner is an error: `missing '`. An empty pair is no word. There is no backslash.

```
/$ cp notes.txt 'my notes'
/$ grep "it's" my' 'notes
/$ echo '$1 *' "$?"
$1 * 0
```

### Lists

| Between two commands | The second runs |
| --- | --- |
| `;` | Always |
| `&&` | When `$?` is 0 |
| `\|\|` | When `$?` is not 0 |

Each of them is its own word, as in `cd src && ls *.c || echo none ; cd ..`. They go from left to right, and a command can be a pipeline. Variables and wildcards are replaced when the turn of a command comes. A script, or a program that has to be built, ends before the next command runs. Ctrl+C drops the rest of the line, and so does `exit` in a script. A missing command is an error: `missing command near &&`.

### Blocks

`if` asks the exit status of a command, and `for` repeats commands for each word of a list ([ADR 0185](adr/0185-blocks-in-the-shell.md)). A block can be on one line or, in a script, on several:

```
/$ if grep milk list.txt ; then vi list.txt ; else echo none ; fi
/$ for f in *.c ; do wc $f ; done
```

```
for f in $@ ; do
  if diff $f old/$f > $f.diff ; then
    rm $f.diff
  elif cp $f new ; then echo $f is new
  fi
done
```

- `then`, `elif`, `else`, `fi`, `do` and `done` begin a line or stand after a `;`. What follows `then`, `else` or `do` may be on the same line.
- The condition is any command or a list with `&&` and `||`; the status of the last one counts. A block cannot itself be a part of `&&` or `||`, or have a redirect.
- The words after `in` are expanded once, before the first round: `*.c`, `$@`, `"$@"` and quotes all work. A variable is one word, as elsewhere. After the loop the variable keeps its last value.
- Eight blocks can be in each other, and three of them loops, counted over all scripts that run (`too many commands`).
- `fi` without an `if` is `misplaced fi`, and an end that does not come is `missing fi` or `missing done`. Such an error ends all scripts.
- Lines that a program queues have no blocks.

### Special parameters

These are replaced where variables are, and mean what they mean in `sh` ([ADR 0152](adr/0152-special-parameters-of-the-shell.md)):

| Parameter | Value |
| --- | --- |
| `$?` | The exit status of the last command |
| `$_` | The last word of the previous command, after wildcards and without redirects; lines that a program queued do not count |
| `$0` | The name of the script as given to `sh`, or `sh` at the prompt |
| `$1` to `$9` | An argument of the script, or nothing; `$10` is `$1` and a `0` |
| `$#` | How many arguments there are |
| `$*`, `$@` | All arguments. In `"`, `"$*"` is one word and `"$@"` one for each |
| `$!` | Nothing, as there are no background jobs |

`$$` stays, as there are no processes. To type `$1` or `$?` as text, put it in `'`.

```
/$ grep zzz notes.txt
/$ echo $?
1
/$ cat notes.txt
milk
/$ wc $_
       1       1       5 notes.txt
```

| Status | After |
| --- | --- |
| 0 | A command that worked, or a variable that was set |
| 1 to 255 | A program that said so: `exit(n)` in C, `EXITST` in assembly |
| 1 | A built-in that failed, a line the shell refused, or a script that could not be read |
| 126 | A program that cannot be loaded |
| 127 | A command or path that does not exist |
| 130 | Ctrl+C |
| 132 | An unknown opcode |

A pipeline has the status of the last stage that ran, a script that of its last command, and a program that queued lines that of the last line that ran. An empty line, a comment and `exit` in a script change nothing. Neither does the build of a program: it sees the `$?` of the command before it, and what follows it in a line or a queue waits until it has run ([ADR 0189](adr/0189-a-build-has-its-own-queue.md)).

### Scripts

`sh file` runs each line of a file as if it was typed, without showing it. From a `#` at the start of a word and outside quotes, the rest of a line is a comment. A line that fails does not stop the script; Ctrl+C, a crash, and a line over 254 characters (`line too long`) do. `exit` ends the script. A script can run another, up to four deep, and `cd` in it stays in effect. Words after the file are its arguments, and each script has its own. A program in a script reads the keyboard as usual. A redirect of `sh` itself does not reach the lines it runs. With the line `cat $1 | grep $2` in a file `find`:

```
/$ sh find notes.txt milk
milk
```

### Redirection and pipes

Any command, built-in or program, takes `< file` (input), `> file` (output, created or truncated), `>> file` (output, added to the end) and `|` between commands. Each operator is its own word: `ls > list.txt`, `cat < a > b`, `cat long.txt | more`. Only the first command of a pipeline may use `<` and only the last may use `>` or `>>`. The host checks the whole line before anything runs and prints `missing file after >`, `too many redirects`, `missing command near |`, `misplaced redirect`, or `path: No such file or directory`. Commands in a pipeline run one after another: each one's output goes to a temporary host file outside the root that the next one reads, so `cat | more` shows nothing until `cat` ends. Output reaches the file through CHROUT and COUT and input comes from RDKEY ($04 at the end), through the standard-I/O port in [the memory map](memory-map.md) (ADR 0068). Full-screen programs such as `vi` should not be redirected. A command cannot read the file its own output goes to: `cat a all > all` puts `cat: all: File is the output` into `all`.

On the screen `ls` prints as many equal columns as fit, in order down each. Into a file or a pipe it prints a name a line, and so it does on the screen when a name is longer than 38 characters (with its `/`) or the directory has more than 255 entries ([ADR 0127](adr/0127-ls-in-columns.md)):

```
/$ ls bin
abc.c        cc.c         cpp.c        mcc.c        sleep.asm    whistle.mp3
asm.c        cecho.c      date.asm     make.c       run.c        vi.asm
carols.c     clock.c      echo.asm     play.asm     sh.asm       xmas.c
carols.h     cplot.c      lunar.c      rails.c      swarm.c
```

`ls -l` prints the type (`-` or `d`), an 8-column size (`-` for directories), and the name:

```
-        5 a.txt
d        - bin/
```

## /bin programs and paths

A command word that contains `/` is a path, resolved from the current directory: `./hi.asm`, `games/life.asm`, `./hello.c`, or `/tools/echo`. `/bin` is not searched for it. Any other command `name` is looked up as `/bin/name`, then `/bin/name.asm`, then `/bin/name.c`. A bare name never runs a file from the current directory; type `./name` for that.

The extension decides the format, for paths and for `/bin` files alike:

- **Binary:** any other file. The first two bytes are the little-endian load address and the rest is the image. The monitor's former `S` command wrote this format ([ADR 0066](adr/0066-load-images.md)).
- **Source:** a file ending in `.asm` is assembled at its origin (`$0A00` by default). A relative `.include` path resolves from the file's own host directory, so `examples/bin/vi.asm` includes `../../include/kernal.asm` and `./hello-world.asm` in `examples/` includes `../include/kernal.asm`. A path that starts with `/` resolves from the mounted root, so `.include "/lib/mcc/crt.asm"` works from any directory ([ADR 0086](adr/0086-mini-c-compiler.md)); `/..` stays at `/`. A read of `/include/<name>` that the root does not have falls back to the system include directory, so `../include/kernal.asm` from the root and `../../include/os.asm` from `/bin` also work for `asm` with `examples/` as the root ([ADR 0097](adr/0097-system-includes-under-slash-include.md)).
- **C:** a file ending in `.c` is built by `cpp`, `mcc` and `asm` and loaded at `$0A00` ([C programs](c.md), [ADR 0159](adr/0159-no-more-cc65.md)). A compile error prints as `name: <error>`.

A program that would write the I/O page `$0800`–`$09FF` or `$D000`–`$FFFF` is refused and memory is left unchanged (`bad: writes firmware at $F000`). An assembly error prints as `name: <error>`.

The shell JSRs the entry address. `ARGPTR` (`$AE`/`$AF`) points at the rest of the command line after the command word, NUL-terminated. Spaces separate the arguments, and a space inside a quoted one is byte 1 (`ARGSP`), which the program has to change back. The program returns to the prompt with RTS. A program can draw in frames: each BRK shows the page, keeps the clock in step, latches a pending key in `KEYLAT`, and continues after the BRK, so `./life.asm` or `./orbits.asm` runs until a key stops it. Ctrl+C stops a program, and an unknown opcode stops it with `name: stopped at $XXXX (unknown)`; either way the shell prompts again. A key the program leaves latched is cleared at the prompt. In the window the title names the running program.

## The macOS app

`make dmg` builds a disk image with `six.app` ([ADR 0150](adr/0150-an-app-for-macos.md)); the [README](../README.md#install-on-macos) says how to install it. Opened, it boots the shell with `~/Documents/six` as `/`. Started with arguments, as in `/Applications/six.app/Contents/MacOS/six -h`, it is the `six` of the command line.

- The first start copies the examples into that folder, and never replaces a file that is there. A new version replaces the files you have not changed. If you delete the whole folder, the next start makes it again.
- `~/Library/Application Support/six/installed` records what was installed. Without it, the app takes every file that differs from its own for yours.
- The programs are built already. Edit a source, and the next run builds it, which takes about a second for a small program and ten for `xmas`.
- An image in `/bin` comes before its source. So after an edit to `sh.asm`, `splash.asm` or a command such as `ls.asm`, build its image: `asm -o /bin/ls /bin/ls.asm`. `cc` builds `run`, `cc`, `asm`, `cpp`, `mcc`, `mcg65` and `make` too, `mcc` and `mcg65` with `-overlay`.
- `/include` is inside the app, so the include files change with it.

## Syscalls

`.include "../../include/os.asm"` after `include/kernal.asm`. Each entry is a `JMP` in the table at `$D900`, but for `SYSSLOT` and the entries that start with `SH`, which are in the resident shell at `$BB00` (all but `SHABORT` and `SHWARM`). Arguments and results sit in zero page `$A0`–`$AF`; data moves through `IOBUF` (`$0400`, 256 bytes). On return carry is clear on success. On failure carry is set and A and `ERRNO` hold the error code.

| Entry | Address | In | Out |
| --- | --- | --- | --- |
| `SYSOPEN` | `$D900` | `PATHPTR`, `OMODE` (0 read, 1 write: create or truncate, 2 append) | `FD`, `SIZE` (3 bytes), `DFLAG` (`$80` for a directory) |
| `SYSREAD` | `$D903` | `FD` | Up to 256 bytes in `IOBUF`, `COUNT` (0 at end of file) |
| `SYSWRITE` | `$D906` | `FD`, `COUNT` (1–256) bytes in `IOBUF` | |
| `SYSCLOSE` | `$D909` | `FD` (`$FF` closes every handle) | |
| `SYSRDIR` | `$D90C` | `FD` of an opened directory | Next name in `IOBUF`, NUL-terminated, `COUNT` = name length (0 at the end), `DFLAG`, `SIZE` |
| `SYSCHDIR` | `$D90F` | `PATHPTR` | |
| `SYSMKDIR` | `$D912` | `PATHPTR` | |
| `SYSGETCWD` | `$D915` | | Current directory in `CWDBUF` (`$0500`), NUL-terminated |
| `SYSEXEC` | `$D918` | `PATHPTR` = a command name or a path | Program loaded by the shell's 6502 loader (ADR 0108), `ENTRY` (`$AB`/`$AC`). After an error `IOBUF` has its text, or is empty when `SHERRT` has it ([ADR 0154](adr/0154-errors-by-number.md)) |
| `SYSSCREEN` | `$D91B` | A nonzero: terminal full screen; A zero: line input | |
| `SHABORT` | `$D921` | (host only) reason in `IOBUF` | Prints it and prompts again; the host resumes a stopped program here |
| `SHWARM` | `$D924` | (host only) | Prompts again; the monitor's `X`/`Q` land here |
| `SYSLOAD` | `$D927` | `PATHPTR` = a path (never `/bin`) | File loaded by the 6502 loader, `ENTRY`; errors as for `SYSEXEC` |
| `SYSREMOVE` | `$D92A` | `PATHPTR` | File removed; `EISDIR` for a directory |
| `SYSRENAME` | `$D92D` | `PATHPTR`, destination in `IOBUF` | Moved, into a directory destination; `ENOENT`, `EISDIR`, `EACCES` ([ADR 0085](adr/0085-rename-syscall.md)) |
| `SYSCLEAR` | `$D936` | | Palette and text page back to the boot defaults; the next prompt is white on black (`clear` uses it, ADR 0110) |
| `SHGETLN` | `$BB0C` | | A line typed with the shell's line editor: `SHLINEN` (`$B0`) characters at `SHLINE` (`$0200`). Carry set for Ctrl+D on an empty line. Uses `$B0`–`$B5` (ADR 0151) |
| `SHERRT` | `$BB0F` | A = an error code | Address of its text in A (low) and X (high); `I/O error` for an unknown one. Clobbers Y (ADR 0153) |
| `SHCOLS` | `$BB12` | `$50` = how many names are in the slots (1–255), `$51` = the longest (1–38) | The names in columns through PRINT and COUT; uses `$00`–`$09`, `$0E`, `$0F`, `$50`–`$55` and `IOBUF` (ADR 0127, ADR 0153) |
| `SYSSLOT` | `$FCD8` | A = 0–254 | Memory manager set to `IOBUF` and slot A, 64 bytes at `$7800` + 64 × A of bank 1; a store of 0 (stash) or 1 (fetch) to `MMCMD` then copies it (ADR 0127) |

Four entries of the ROM are gone ([ADR 0153](adr/0153-shell-routines-out-of-the-rom.md)): `SHERRT` replaces `SYSERRT`, `SHCOLS` replaces `SYSCOLS`, `examples/lib/bin/num8.asm` replaces `SYSNUM8`, and `SYSMATCH` is private to the shell.

`/dev/serial` is the serial line of `six -serial host:port`, or of `six -serial :port`, which waits for a caller on this computer ([ADR 0160](adr/0160-serial-port.md)). `ls > /dev/serial` sends a listing, and `cat < /dev/serial` shows what comes until the other side hangs up or Ctrl+C is pressed. As with files, Return is LF on the line; a program that opens `/dev/serial` gets the bytes as they are. Without a line it is `I/O error`. `sh < /dev/serial > /dev/serial` lets the caller type commands: do that only if you trust whoever can call.

Reading `/dev/tty` through `SYSREAD` returns typed keys: it waits for one, then takes any more that are ready, Return as `$0D`, with no echo; Ctrl+C or the end of input gives 0 bytes ([ADR 0112](adr/0112-tty-reads-the-keyboard.md)).

Four handles can be open at once. Paths are absolute or relative to the current directory. The shell closes every handle and leaves full screen before each prompt.

| Code | Name | Meaning |
| --- | --- | --- |
| 2 | `ENOENT` | No such file or directory |
| 5 | `ERRIO` | I/O error |
| 8 | `ENOEXEC` | Not an executable, or it writes firmware |
| 9 | `EBADF` | Bad handle |
| 13 | `EACCES` | Outside the mounted root |
| 16 | `EBUSY` | The file is the output of the command |
| 17 | `EEXIST` | File exists |
| 20 | `ENOTDIR` | Not a directory |
| 21 | `EISDIR` | Is a directory |
| 24 | `EMFILE` | No free handle |
| 38 | `ENOSYS` | No mounted root |

Each stub stores a request code 13–22 at `$93` and calls the yield RTS at `$F7F0`, like the monitor's host requests.

## Memory

| Range | Use |
| --- | --- |
| `$40`–`$4C`, `$B0`–`$BF` | Shell scratch |
| `$A0`–`$AF` | Syscall arguments and results |
| `$0200`–`$02FF` | Typed line, split into words in place |
| `$0400`–`$04FF` | `IOBUF` |
| `$0500`–`$05FF` | `CWDBUF` |
| `$0600`–`$06FF` | Copy of the typed line; `ARGPTR` points into it |
| `$0700`–`$07FF` | Reserved for the OS (vi keeps its path here) |
| `$0800`–`$09FF` | I/O page (soft switches, `BANKSEL`, memory manager, standard I/O, file device, clock) |
| `$0A00`–`$CFFF` | `/bin` programs (load at `$0A00`) |
| `$7800`–`$B7FF` | The overlay window of a program with `.overlay` segments (16 KB); the loader puts segments 0 to 5 in aux banks 2 and 3, and the program reads 6 to 31 from its image ([ADR 0091](adr/0091-mini-c-overlays.md), [ADR 0110](adr/0110-shell-in-bin.md), [ADR 0130](adr/0130-segments-in-the-image-file.md)) |
| `$BB00`–`$C7FF` | The resident shell, `/bin/sh`; programs may not write it |
| `$B400`–`$BAFF` | Free for programs. Two parts of the shell come here for a moment, while a line is read or Tab works, and what was there comes back ([ADR 0156](adr/0156-quotes-and-lists.md), [ADR 0185](adr/0185-blocks-in-the-shell.md)) |
| `$C800`–`$CFFF` | C stack of a program. Before every line the shell puts its second part here, so nothing a program left survives ([ADR 0144](adr/0144-second-part-of-the-shell.md)) |
| `$D900`–`$EFFF` | Syscall and loader ROM |

## vi

`vi path` runs `examples/bin/vi.asm`. It reads the file through `SYSOPEN`/`SYSREAD` into a gap buffer in aux bank 3 behind the `$2000`–`$9FFF` window with `BANKSEL` `$03` (files over 32768 bytes are refused), keeps the text from before the last change in the upper half of that bank for `u` ([ADR 0146](adr/0146-vi-search-replace-undo.md)), notes keys for `.` in `$0500`–`$06FF` ([ADR 0155](adr/0155-vi-operators-and-repeat.md)), stashes each screen row into the text bank through the memory manager, puts `BANKSEL` back on exit, uses `SYSSCREEN` for full screen, and writes `:w` through `SYSWRITE` in 256-byte blocks. Keys are listed in the [README](../README.md#vi).
