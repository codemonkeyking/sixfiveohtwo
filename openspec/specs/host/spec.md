# host Specification

## Purpose

Says what `go65` does: it creates the machine, loads the firmware, and runs files, the monitor or the shell, in a window or a terminal.

## Requirements

### Requirement: A computer loads the firmware
Creating a computer MUST assemble `rom/kernal.asm` and `rom/monitor.asm` into the 64KiB map and MUST load the default palette at text bank `$1300`.

#### Scenario: Monitor sits at $F000
- **WHEN** a computer is created
- **THEN** memory at `$F000` contains the assembled monitor
- **AND** the RGBA table at text bank `$1300` is initialized

### Requirement: The launch starts the resident monitor
When `go65` is invoked with no file operands, it MUST create the computer, set the program counter to `$F000`, and run until quit. It MUST NOT parse typed lines as monitor commands in the host.

#### Scenario: Process entry
- **WHEN** `go65` starts with a TTY and no file operands
- **THEN** the resident routine at `$F000` owns the `*` prompt
- **AND** the launch package does not dispatch examine, deposit, or GO from a typed line

### Requirement: The host assembler builds the firmware
The host assembler MUST honor origin, labels, macros, and documented NMOS mnemonics so `rom/kernal.asm` and `rom/monitor.asm` assemble.

#### Scenario: Immediate LDA
- **WHEN** the host assembles `* = $0800` then `LDA #$42`
- **THEN** memory `$0800` is `$A9` and `$0801` is `$42`

#### Scenario: Bad source
- **WHEN** the host assembles a sequence it cannot encode
- **THEN** it reports an error
- **AND** memory is unchanged

### Requirement: Firmware-owned session
Keyboard bytes MUST fill `$27` with bit 7 set at `$FD0C`. Monitor commands MUST run in resident firmware. Host GO MUST pause at RDKEY and YIELD.

#### Scenario: RDKEY fill
- **GIVEN** a computer waiting at `$FD0C` with `$27` empty
- **WHEN** the host supplies one input byte
- **THEN** `$27` holds that byte with bit 7 set
- **AND** the program counter is not reset

### Requirement: go65 prints common help flags
`go65` MUST accept `-h` and `-help`. It MUST print usage on stdout and exit 0 without creating a session.

#### Scenario: Help
- **WHEN** `go65` is invoked with `-h` or `-help`
- **THEN** it prints usage that names assembly file operands
- **AND** it does not start the resident monitor

### Requirement: go65 loads assembly files into the machine
When `go65` is given one or more paths, it MUST assemble each file in order into the same 64KiB map. A path it cannot read or assemble MUST be reported as an error and MUST leave the processor unchanged for that failed assemble.

#### Scenario: Load hello.asm
- **WHEN** `go65` is given `examples/hello-world.asm`
- **THEN** that source is assembled into memory at its origin

#### Scenario: Bad source
- **WHEN** a listed file cannot be assembled
- **THEN** `go65` reports the error
- **AND** it does not start the resident monitor

### Requirement: go65 executes loaded files then exits
After successful loads, `go65` MUST execute from the first file origin, or from `$0A00` when no origin was set. When that run stops with RTS or an unknown opcode, it MUST exit without starting the resident monitor. A pause at RDKEY MUST NOT count as completion.

#### Scenario: hello.asm then exit
- **WHEN** `go65` is given `examples/hello-world.asm`
- **THEN** it executes the loaded program
- **AND** when that run completes it does not start the resident monitor

#### Scenario: RDKEY is not complete
- **WHEN** `go65` runs a loaded program that pauses at RDKEY
- **THEN** it does not exit solely because of that pause

### Requirement: go65 resumes RDKEY from the keyboard device
When a loaded `.asm` run pauses at RDKEY, `go65` MUST fill `$27` from the keyboard device and resume. Exhausted input or Ctrl+C MUST end the process without starting the monitor.

#### Scenario: One key then resume
- **GIVEN** a file run paused at `$FD0C` with `$27` empty
- **WHEN** the keyboard device supplies `$31`
- **THEN** `$27` is `$B1`
- **AND** execution continues

### Requirement: go65 uses the display device and clock instead of BRK polling
When `go65` runs `.asm` files on a TTY, it MUST attach the display device and pace GO with the CPU clock. It MUST NOT repaint the text page from a launch `showPage` helper on `BRK`, and MUST NOT sleep a fixed frame delay on `BRK`.

#### Scenario: No BRK slideshow
- **WHEN** a reader inspects the `go65` launch for assembly-file TTY runs
- **THEN** it does not call a launch-local text-page dump after each `BRK`
- **AND** it does not sleep a fixed 50 ms after each `BRK`

### Requirement: go65 opens a text window on graphical file runs
When `go65` runs `.asm` files on a graphical session and headless mode is not asked for, it MUST attach a text window to the display device and flush that window when video RAM is dirty. It MUST NOT require stdin to be a TTY in order to open the window. When a window cannot be created, it MUST keep the TTY ANSI paint if stdin is a TTY, except that headless mode also requires stdout to be a TTY.

#### Scenario: Graphical assembly run
- **WHEN** `go65` runs an `.asm` file on a graphical session
- **THEN** a text window is attached to the display device

#### Scenario: Headless keeps ANSI
- **WHEN** `go65` runs an `.asm` file without a display
- **THEN** dirty video RAM still paints with TTY ANSI if stdin is a TTY

### Requirement: go65 RDKEY uses window keys
When a loaded `.asm` run pauses at RDKEY and a text window is attached, `go65` MUST fill `$27` from the window. It MUST NOT require a TTY read for that key.

#### Scenario: Window key then resume
- **GIVEN** a file run paused at `$FD0C` with a text window attached and `$27` empty
- **WHEN** the window supplies `$31`
- **THEN** `$27` is `$B1`
- **AND** execution continues

### Requirement: go65 peeks a key on BRK
When a loaded `.asm` run stops on BRK, `go65` MUST try a non-blocking keyboard fill into `$27`. It MUST resume without waiting if no key is ready. A ready key MUST set `$27` with bit 7 set. Ctrl+C MUST end the process without starting the monitor.

#### Scenario: Key on a frame
- **GIVEN** a file run stopped on BRK with `$27` empty
- **WHEN** the keyboard device has `$31` ready without blocking
- **THEN** `$27` is `$B1`
- **AND** execution continues

#### Scenario: No key keeps going
- **GIVEN** a file run stopped on BRK with `$27` empty
- **WHEN** no key is ready
- **THEN** `$27` stays `$00`
- **AND** execution continues

### Requirement: go65 exposes the clock rate

`go65` MUST accept a flag that sets the clock Hertz. Omitting the flag MUST keep the Apple IIe-class default.

#### Scenario: Default hz
- **WHEN** `go65` runs an `.asm` file without a rate flag
- **THEN** the clock rate is 1,023,000 Hz

### Requirement: go65 -root boots the OS shell
`go65 -root dir` MUST mount `dir` as the OS root and start the shell in the text window when one opens, or else in the terminal, instead of the monitor. A `dir` that does not exist or is not a directory MUST make go65 exit with an error naming it. `-root` with `.asm` files MUST be an error.

#### Scenario: Missing root
- **WHEN** go65 is run with `-root /no/such/dir`
- **THEN** it exits with an error naming `/no/such/dir`

#### Scenario: Shell instead of monitor
- **GIVEN** an existing directory `disk`
- **WHEN** go65 is run with `-root disk`
- **THEN** the first prompt is `/$ ` and not the monitor's `* `

### Requirement: Ctrl+C stops the program that the shell runs
SIGINT during a program that the shell runs MUST return to the prompt. At any other time it MUST end `go65`.

#### Scenario: Endless program
- **GIVEN** a shell session that runs an endless loop
- **WHEN** the process gets SIGINT
- **THEN** the shell prints `interrupted` and its prompt

#### Scenario: At the prompt
- **WHEN** the process gets SIGINT while the shell waits for a line
- **THEN** the process ends by the signal

### Requirement: The window draws sharp text
The window MUST draw the characters of the text page from an outline font at the resolution of the display, and keep the shape of the text page and of the bitmap when its size changes.

#### Scenario: Display with two pixels to a point
- **WHEN** the window opens on it
- **THEN** each character is drawn in a cell of 16×32 pixels, not enlarged from a smaller one

#### Scenario: Wide window
- **WHEN** the operator makes the window wider than the picture
- **THEN** the picture stays centered with black beside it

### Requirement: Closing the window ends the run
When the operator closes the window or quits the application, `go65` MUST end the run at the next slice, frame or wait for a key, and MUST finish the files it records.

#### Scenario: Program that never reads keys
- **GIVEN** a program in a window that loops without BRK
- **WHEN** the operator closes the window
- **THEN** the process ends, and a `-wav` file is complete

### Requirement: Ctrl+C in the window
Ctrl+C in the window MUST stop a program that the shell runs, and MUST close the window at any other time.

#### Scenario: Endless program
- **GIVEN** a shell in the window that runs an endless loop
- **WHEN** the operator types Ctrl+C
- **THEN** the shell prints `interrupted` and its prompt

#### Scenario: At the prompt
- **WHEN** the operator types Ctrl+C at the prompt
- **THEN** the program ends

### Requirement: Window runs are heard
A run with a window MUST play its sound on the default output, with no silence added inside a sound and no change to its pitch when the output has another rate. If there is no output, the run MUST go on after one warning. Headless runs MUST NOT open one.

#### Scenario: Song
- **WHEN** a window run plays a steady tone for a minute, with one frame a second 50 ms late
- **THEN** there is no silence in the tone

#### Scenario: Output with another rate
- **GIVEN** an output that runs at 48,000 samples a second
- **WHEN** a tone of 1,000 Hz is played
- **THEN** the output gets a tone of 1,000 Hz with the same loudness

### Requirement: MP3 files sound as in ffmpeg
Decoded samples of an undamaged MP3 file MUST be within 2 steps of 32,768 of what ffmpeg decodes.

#### Scenario: Stereo file
- **WHEN** a stereo file whose channels differ is decoded
- **THEN** no sample differs from ffmpeg's by more than 2
