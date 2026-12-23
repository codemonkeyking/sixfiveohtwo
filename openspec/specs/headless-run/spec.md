# headless-run Specification

## Purpose

Lets operators and tests run `go65` without a window, read what the machine shows from the terminal or a file, and capture the screen as an image.

## Requirements

### Requirement: Headless mode opens no window
With `-headless`, or with `GO65_NO_WINDOW` set, `go65` MUST NOT open a window for a `.asm` run, the monitor, or the shell. Keys MUST come from stdin.

#### Scenario: Headless shell on a desktop
- **WHEN** `go65 -headless -root examples` reads `cat hello.c` from piped stdin
- **THEN** no window opens
- **AND** the output is on stdout
- **AND** go65 exits when stdin ends

### Requirement: Headless file runs print the final page
When a headless `.asm` run ends in text mode and stdin or stdout is not a terminal, `go65` MUST print the 24 rows of the text page to stdout once, with no escape sequences. Glyph `$00` MUST print as a space, other non-printable bytes as `.`, and trailing spaces MUST be dropped.

#### Scenario: Output read from a file
- **WHEN** `go65 -headless examples/hello-world.asm > out.txt` runs
- **THEN** `out.txt` holds the program's text
- **AND** it contains no escape byte

#### Scenario: Bitmap mode
- **WHEN** a headless run ends with `$28` set to `$01`
- **THEN** no text page is printed

### Requirement: A file run can be bounded in cycles
With `-cycles n` (n greater than 0), a `.asm` run or a `-root` session MUST stop at the first host stop at or after `n` cycles and count as a successful end. The same program, input and `n` MUST leave the same screen. `n` of 0 or less, or `-cycles` with neither `.asm` files nor `-root`, MUST be an error.

#### Scenario: Endless program
- **WHEN** `go65 -headless -cycles 2000000` runs a program that never returns
- **THEN** go65 exits 0

#### Scenario: No files
- **WHEN** `go65 -cycles 100` is given no files and no `-root`
- **THEN** it exits with an error naming `-cycles`

#### Scenario: Endless shell program
- **WHEN** `go65 -headless -root dir -cycles 5000000` reads the name of a program that never returns
- **THEN** go65 exits 0 with that program's screen still shown

### Requirement: A screenshot is written when the run ends
With `-screenshot path`, `go65` MUST write a PNG of the screen to `path` when the run or session ends, including a run that ends with a program error. A path that cannot be written MUST make go65 exit non-zero with an error naming it.

#### Scenario: Screenshot of a file run
- **WHEN** `go65 -headless -screenshot hello.png examples/hello-world.asm` runs
- **THEN** `hello.png` is a PNG showing the program's text

#### Scenario: Unwritable path
- **WHEN** the path is in a directory that does not exist
- **THEN** go65 exits non-zero and names the path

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
- **WHEN** `go65 -headless -wav out.wav examples/beep.asm` runs
- **THEN** `out.wav` holds the program's notes and no audio device is opened

#### Scenario: Unwritable path
- **WHEN** `-wav` names a file in a directory that does not exist
- **THEN** go65 fails with an error naming `-wav`

### Requirement: A bounded session outlives its input
In a `-root` session with `-cycles`, the end of stdin MUST NOT stop a program that polls for keys; it MUST run until it returns or the bound is reached. A key wait after the end of stdin MUST end the session. Without `-cycles`, the end of stdin MUST still interrupt such a program.

#### Scenario: Program that ends on any key
- **WHEN** `echo xmas | go65 -headless -root examples -cycles 20000000` runs
- **THEN** `xmas` runs until the bound

#### Scenario: Program returns before the bound
- **WHEN** the program returns to the shell and stdin has ended
- **THEN** the session ends there

#### Scenario: No bound
- **WHEN** the same input is given without `-cycles`
- **THEN** the program is interrupted, as before

### Requirement: A run can be recorded as a video
With `-video file.mp4`, `go65` MUST write the run or session to that file as an MP4 with H.264 video and AAC sound, including a run that ends with a program error. It MUST work with and without a window, and together with `-wav` and `-screenshot`.

#### Scenario: Headless recording
- **WHEN** `go65 -headless -video beep.mp4 examples/beep.asm` runs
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
If `ffmpeg` is not installed or the output directory cannot be written, `go65` MUST fail before the run with an error naming `-video`. If encoding fails, it MUST exit non-zero with an error naming `-video` and the encoder's message. A failed recording MUST leave any existing file at the path unchanged.

#### Scenario: No ffmpeg
- **WHEN** `-video` is given and `ffmpeg` is not on the path
- **THEN** go65 runs nothing and its error names `-video` and `ffmpeg`

#### Scenario: Encoder fails
- **WHEN** `ffmpeg` exits with an error during the run
- **THEN** go65 exits non-zero with its message and leaves no temporary files

### Requirement: Headless recordings are not paced
A headless `-video` run whose stdin is not a terminal MUST NOT wait for the `-hz` clock. The recorded timing MUST still follow `-hz`.

#### Scenario: Faster than real time
- **WHEN** a program that halts on the timer for 60 seconds of cycles is recorded headless from piped input
- **THEN** go65 never sleeps to pace it, and the video lasts 60 seconds
