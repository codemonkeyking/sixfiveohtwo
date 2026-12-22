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
With `-cycles n` (n greater than 0), a `.asm` run MUST stop at the first host stop at or after `n` cycles and count as a successful end. The same program, input and `n` MUST leave the same screen. `n` of 0 or less, or `-cycles` without `.asm` files, MUST be an error.

#### Scenario: Endless program
- **WHEN** `go65 -headless -cycles 2000000` runs a program that never returns
- **THEN** go65 exits 0

#### Scenario: No files
- **WHEN** `go65 -cycles 100` is given no files
- **THEN** it exits with an error naming `-cycles`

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
