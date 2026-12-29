# headless-run Specification

## Purpose

Lets operators and tests run `six` without a window, read what the machine shows from the terminal or a file, and capture the screen as an image.

## Requirements

### Requirement: Headless mode opens no window
With `-headless`, or with `SIX_NO_WINDOW` set, `six` MUST NOT open a window for a `.asm` run, the monitor, or the shell. Keys MUST come from stdin.

#### Scenario: Headless shell on a desktop
- **WHEN** `six -headless -root examples` reads `cat hello.c` from piped stdin
- **THEN** no window opens
- **AND** the output is on stdout
- **AND** `six` exits when stdin ends

### Requirement: Headless file runs print the final page
When a headless `.asm` run ends in text mode and stdin or stdout is not a terminal, `six` MUST print the 24 rows of the text page to stdout once, with no escape sequences. Glyph `$00` MUST print as a space, other non-printable bytes as `.`, and trailing spaces MUST be dropped.

#### Scenario: Output read from a file
- **WHEN** `six -headless examples/hello-world.asm > out.txt` runs
- **THEN** `out.txt` holds the program's text
- **AND** it contains no escape byte

#### Scenario: Bitmap mode
- **WHEN** a headless run ends with `$28` set to `$01`
- **THEN** no text page is printed

### Requirement: A file run can be bounded in cycles
With `-cycles n` (n greater than 0), a `.asm` run or a `-root` session MUST stop at the first host stop at or after `n` cycles and count as a successful end. The same program, input and `n` MUST leave the same screen. `n` of 0 or less, or `-cycles` with neither `.asm` files nor `-root`, MUST be an error.

#### Scenario: Endless program
- **WHEN** `six -headless -cycles 2000000` runs a program that never returns
- **THEN** `six` exits 0

#### Scenario: No files
- **WHEN** `six -cycles 100` is given no files and no `-root`
- **THEN** it exits with an error naming `-cycles`

#### Scenario: Endless shell program
- **WHEN** `six -headless -root dir -cycles 5000000` reads the name of a program that never returns
- **THEN** `six` exits 0 with that program's screen still shown

### Requirement: A screenshot is written when the run ends
With `-screenshot path`, `six` MUST write a PNG of the screen to `path` when the run or session ends, including a run that ends with a program error. A path that cannot be written MUST make `six` exit non-zero with an error naming it.

#### Scenario: Screenshot of a file run
- **WHEN** `six -headless -screenshot hello.png examples/hello-world.asm` runs
- **THEN** `hello.png` is a PNG showing the program's text

#### Scenario: Unwritable path
- **WHEN** the path is in a directory that does not exist
- **THEN** `six` exits non-zero and names the path

### Requirement: The screenshot matches the display mode
In text mode the PNG MUST be 640×384: each of the 80×24 cells an 8×16 block drawn with the built-in 8×8 font, rows doubled, in the cell's palette colors. In bitmap mode it MUST be 640×400: the picture the window would show, each pixel doubled both ways.

#### Scenario: Text colors
- **GIVEN** the home cell holds `A` with color `$17`
- **WHEN** a screenshot is taken
- **THEN** the top-left 8×16 block uses only palette colors 1 and 7

#### Scenario: Bitmap pixel
- **GIVEN** `$28` is `$01` and the shown bank's first byte is `$02`
- **WHEN** a screenshot is taken
- **THEN** the top-left 2×2 pixels are palette color 2

### Requirement: Headless sessions draw visible text
A headless monitor or shell session MUST start with the text page cleared to light gray on black, as a window session does.

#### Scenario: Shell screenshot
- **WHEN** a headless shell prints a line and `-screenshot` is given
- **THEN** that line is legible in the PNG

### Requirement: A run can record its sound
With `-wav file.wav`, a run SHALL write its sound to that file as mono 16-bit PCM, covering the run's cycles with silence where no tone is on. The same program, input, `-hz` and `-cycles` MUST give the same bytes. A file that cannot be written MUST be an error naming `-wav`.

#### Scenario: Headless recording
- **WHEN** `six -headless -wav out.wav examples/beep.asm` runs
- **THEN** `out.wav` holds the program's notes and no audio device is opened

#### Scenario: Unwritable path
- **WHEN** `-wav` names a file in a directory that does not exist
- **THEN** `six` fails with an error naming `-wav`

### Requirement: A bounded session outlives its input
In a `-root` session with `-cycles`, the end of stdin MUST NOT stop a program that polls for keys; it MUST run until it returns or the bound is reached. A key wait after the end of stdin MUST end the session. Without `-cycles`, the end of stdin MUST still interrupt such a program.

#### Scenario: Program that ends on any key
- **WHEN** `echo xmas | six -headless -root examples -cycles 20000000` runs
- **THEN** `xmas` runs until the bound

#### Scenario: Program returns before the bound
- **WHEN** the program returns to the shell and stdin has ended
- **THEN** the session ends there

#### Scenario: No bound
- **WHEN** the same input is given without `-cycles`
- **THEN** the program is interrupted, as before

### Requirement: A run can be recorded as a video
With `-video file.mp4`, `six` MUST write the run or session to that file as an MP4 with H.264 video and AAC sound, including a run that ends with a program error. It MUST work with and without a window, and together with `-wav` and `-screenshot`.

#### Scenario: Headless recording
- **WHEN** `six -headless -video beep.mp4 examples/beep.asm` runs
- **THEN** `beep.mp4` holds the program's screen and its notes, and no window or audio device is opened

### Requirement: Video frames follow the machine
The video MUST have 60 frames for each second of recorded sound. Each frame MUST show the last screen presented at or before its time, where a screen is presented at each frame call, timer halt and key wait. The last frame MUST show the final screen. Time spent waiting for a key MUST add no frames.

#### Scenario: Picture and sound in step
- **WHEN** a program presents a new screen and starts a tone in the same tick, one second into the run
- **THEN** both first appear within one frame of one second into the video

#### Scenario: Slow typing
- **WHEN** the user waits ten seconds at the shell prompt
- **THEN** the video is not ten seconds longer

#### Scenario: Same run twice
- **WHEN** a program that does not read the real-time clock is recorded twice with the same input, `-hz` and `-cycles`
- **THEN** both recordings have the same frames and sound samples

### Requirement: The video has one size
Every frame MUST be 1280×800: the screenshot picture with each pixel doubled both ways, and in text mode centered between black bars of 16 rows above and below.

#### Scenario: Mode change
- **WHEN** a program goes from text to bitmap mode and back
- **THEN** all frames are 1280×800 and the text is not stretched

### Requirement: Video errors are reported
If `ffmpeg` is not installed or the output directory cannot be written, `six` MUST fail before the run with an error naming `-video`. If encoding fails, it MUST exit non-zero with an error naming `-video` and the encoder's message. A failed recording MUST leave any existing file at the path unchanged.

#### Scenario: No ffmpeg
- **WHEN** `-video` is given and `ffmpeg` is not on the path
- **THEN** `six` runs nothing and its error names `-video` and `ffmpeg`

#### Scenario: Encoder fails
- **WHEN** `ffmpeg` exits with an error during the run
- **THEN** `six` exits non-zero with its message and leaves no temporary files

### Requirement: Headless recordings are not paced
A headless `-video` run whose stdin is not a terminal MUST NOT wait for the `-hz` clock. The recorded timing MUST still follow `-hz`.

#### Scenario: Faster than real time
- **WHEN** a program that halts on the timer for 60 seconds of cycles is recorded headless from piped input
- **THEN** `six` never sleeps to pace it, and the video lasts 60 seconds

### Requirement: A run can be profiled
With `-profile file`, where the file is the `.asm` or, with `-root`, the `.c` source of the program, `six` MUST print a table when the run ends: for each routine that ran its own cycles and their share, the cycles including what it called, and the number of calls, with the most cycles first, and the total. A source that cannot be read or built MUST be an error naming `-profile`.

#### Scenario: A file run
- **WHEN** a routine of 57 cycles is called three times
- **THEN** its row has 171 cycles and 3 calls

#### Scenario: A C program in the shell
- **WHEN** `six -headless -root dir -profile dir/p.c` reads `./p.c`
- **THEN** the table names the functions of `p.c`

#### Scenario: No root
- **WHEN** a `.c` file is given without `-root`
- **THEN** `six` exits with an error naming `-profile`

### Requirement: Screenshots at ticks
With `-screenshot file.png -ticks n,m`, `six` MUST also write `file-n.png` and `file-m.png` with the screen at the first stop at or after `n` and `m` times 17,050 cycles of the run. A number below 1, or `-ticks` without `-screenshot`, MUST be an error, and so MUST a run that ends before the last tick.

#### Scenario: Two ticks
- **WHEN** a program that changes the screen each tick runs with `-ticks 3,12`
- **THEN** the two pictures differ

#### Scenario: A short run
- **WHEN** the run ends before tick 500
- **THEN** the error names tick 500

### Requirement: A run can tell which lines ran
With `-coverage file,file`, where the files are the `.asm` or, with `-root`, the `.c` sources of programs, `six` MUST print a table when the run ends. For each source file it MUST have how many of the lines with instructions ran in any of these programs, the numbers of those that never did, and those with a conditional branch that went only one way.

#### Scenario: One assembly file
- **WHEN** a program with a branch over two lines runs with `-coverage`
- **THEN** the table lists the two lines as never run, and the branch as going one way

#### Scenario: Segments
- **WHEN** a C program has functions in two segments, and calls one of them
- **THEN** only the lines of that one have run

### Requirement: Coverage is of the named programs and not of tests
In a `-root` session only runs of the programs named with `-coverage` MUST count. Files whose names end in `_test` and those of `lib/test` MUST be left out of the table.

#### Scenario: Two tests of one file
- **WHEN** one test calls a routine of `part.asm` and another test calls a second one
- **THEN** the lines of both routines have run, and the tests have no rows

### Requirement: Coverage refuses what it cannot follow
Two programs with the same name, `-profile` beside `-coverage`, and a source that cannot be read or built MUST be errors that name `-coverage`.

#### Scenario: The same name twice
- **WHEN** `-coverage a/p.asm,b/p.asm` is given
- **THEN** `six` exits with an error naming `p`

### Requirement: A profile counts recursive calls once
In the table of `-profile`, recursive calls MUST NOT be counted twice.

#### Scenario: A routine that calls itself
- **WHEN** a routine calls itself three times and returns
- **THEN** its cycles including what it called are no more than the total

### Requirement: A profile of a session counts one program
In a `-root` session with `-profile`, only runs of the program with that name MUST count.

#### Scenario: Another program runs too
- **GIVEN** a session with `-profile dir/p.c`
- **WHEN** it runs `./q.c` and then `./p.c`
- **THEN** no routine of `q.c` is in the table

### Requirement: A profile shows the ROM apart
In the table of `-profile`, code of the ROM MUST have a row of its own.

#### Scenario: A program that prints
- **WHEN** a profiled program calls COUT
- **THEN** the cycles spent in the ROM are in the row of the ROM
