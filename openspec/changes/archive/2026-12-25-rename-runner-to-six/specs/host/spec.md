# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: go65 prints common help flags`
- TO: `### Requirement: `six` prints common help flags`

- FROM: `### Requirement: go65 loads assembly files into the machine`
- TO: `### Requirement: `six` loads assembly files into the machine`

- FROM: `### Requirement: go65 executes loaded files then exits`
- TO: `### Requirement: `six` executes loaded files then exits`

- FROM: `### Requirement: go65 resumes RDKEY from the keyboard device`
- TO: `### Requirement: `six` resumes RDKEY from the keyboard device`

- FROM: `### Requirement: go65 uses the display device and clock instead of BRK polling`
- TO: `### Requirement: `six` uses the display device and clock instead of BRK polling`

- FROM: `### Requirement: go65 opens a text window on graphical file runs`
- TO: `### Requirement: `six` opens a text window on graphical file runs`

- FROM: `### Requirement: go65 RDKEY uses window keys`
- TO: `### Requirement: `six` RDKEY uses window keys`

- FROM: `### Requirement: go65 peeks a key on BRK`
- TO: `### Requirement: `six` peeks a key on BRK`

- FROM: `### Requirement: go65 exposes the clock rate`
- TO: `### Requirement: `six` exposes the clock rate`

- FROM: `### Requirement: go65 -root boots the OS shell`
- TO: `### Requirement: `six` -root boots the OS shell`

## MODIFIED Requirements

### Requirement: The launch starts the resident monitor
When `six` is invoked with no file operands, it MUST create the computer, set the program counter to `$F000`, and run until quit. It MUST NOT parse typed lines as monitor commands in the host.

#### Scenario: Process entry
- **WHEN** `six` starts with a TTY and no file operands
- **THEN** the resident routine at `$F000` owns the `*` prompt
- **AND** the launch package does not dispatch examine, deposit, or GO from a typed line

### Requirement: `six` prints common help flags
`six` MUST accept `-h` and `-help`. It MUST print usage on stdout and exit 0 without creating a session.

#### Scenario: Help
- **WHEN** `six` is invoked with `-h` or `-help`
- **THEN** it prints usage that names assembly file operands
- **AND** it does not start the resident monitor

### Requirement: `six` loads assembly files into the machine
When `six` is given one or more paths, it MUST assemble each file in order into the same 64KiB map. A path it cannot read or assemble MUST be reported as an error and MUST leave the processor unchanged for that failed assemble.

#### Scenario: Load hello.asm
- **WHEN** `six` is given `examples/hello-world.asm`
- **THEN** that source is assembled into memory at its origin

#### Scenario: Bad source
- **WHEN** a listed file cannot be assembled
- **THEN** `six` reports the error
- **AND** it does not start the resident monitor

### Requirement: `six` executes loaded files then exits
After successful loads, `six` MUST execute from the first file origin, or from `$0A00` when no origin was set. When that run stops with RTS or an unknown opcode, it MUST exit without starting the resident monitor. A pause at RDKEY MUST NOT count as completion.

#### Scenario: hello.asm then exit
- **WHEN** `six` is given `examples/hello-world.asm`
- **THEN** it executes the loaded program
- **AND** when that run completes it does not start the resident monitor

#### Scenario: RDKEY is not complete
- **WHEN** `six` runs a loaded program that pauses at RDKEY
- **THEN** it does not exit solely because of that pause

### Requirement: `six` resumes RDKEY from the keyboard device
When a loaded `.asm` run pauses at RDKEY, `six` MUST fill `$27` from the keyboard device and resume. Exhausted input or Ctrl+C MUST end the process without starting the monitor.

#### Scenario: One key then resume
- **GIVEN** a file run paused at `$FD0C` with `$27` empty
- **WHEN** the keyboard device supplies `$31`
- **THEN** `$27` is `$B1`
- **AND** execution continues

### Requirement: `six` uses the display device and clock instead of BRK polling
When `six` runs `.asm` files on a TTY, it MUST attach the display device and pace GO with the CPU clock. It MUST NOT repaint the text page from a launch `showPage` helper on `BRK`, and MUST NOT sleep a fixed frame delay on `BRK`.

#### Scenario: No BRK slideshow
- **WHEN** a reader inspects the `six` launch for assembly-file TTY runs
- **THEN** it does not call a launch-local text-page dump after each `BRK`
- **AND** it does not sleep a fixed 50 ms after each `BRK`

### Requirement: `six` opens a text window on graphical file runs
When `six` runs `.asm` files on a graphical session and headless mode is not asked for, it MUST attach a text window to the display device and flush that window when video RAM is dirty. It MUST NOT require stdin to be a TTY in order to open the window. When a window cannot be created, it MUST keep the TTY ANSI paint if stdin is a TTY, except that headless mode also requires stdout to be a TTY.

#### Scenario: Graphical assembly run
- **WHEN** `six` runs an `.asm` file on a graphical session
- **THEN** a text window is attached to the display device

#### Scenario: Headless keeps ANSI
- **WHEN** `six` runs an `.asm` file without a display
- **THEN** dirty video RAM still paints with TTY ANSI if stdin is a TTY

### Requirement: `six` RDKEY uses window keys
When a loaded `.asm` run pauses at RDKEY and a text window is attached, `six` MUST fill `$27` from the window. It MUST NOT require a TTY read for that key.

#### Scenario: Window key then resume
- **GIVEN** a file run paused at `$FD0C` with a text window attached and `$27` empty
- **WHEN** the window supplies `$31`
- **THEN** `$27` is `$B1`
- **AND** execution continues

### Requirement: `six` peeks a key on BRK
When a loaded `.asm` run stops on BRK, `six` MUST try a non-blocking keyboard fill into `$27`. It MUST resume without waiting if no key is ready. A ready key MUST set `$27` with bit 7 set. Ctrl+C MUST end the process without starting the monitor.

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

### Requirement: `six` exposes the clock rate

`six` MUST accept a flag that sets the clock Hertz. Omitting the flag MUST keep the Apple IIe-class default.

#### Scenario: Default hz
- **WHEN** `six` runs an `.asm` file without a rate flag
- **THEN** the clock rate is 1,023,000 Hz

### Requirement: `six` -root boots the OS shell
`six -root dir` MUST mount `dir` as the OS root and start the shell in the text window when one opens, or else in the terminal, instead of the monitor. A `dir` that does not exist or is not a directory MUST make `six` exit with an error naming it. `-root` with `.asm` files MUST be an error.

#### Scenario: Missing root
- **WHEN** `six` is run with `-root /no/such/dir`
- **THEN** it exits with an error naming `/no/such/dir`

#### Scenario: Shell instead of monitor
- **GIVEN** an existing directory `disk`
- **WHEN** `six` is run with `-root disk`
- **THEN** the first prompt is `/$ ` and not the monitor's `* `

### Requirement: Ctrl+C stops the program that the shell runs
SIGINT during a program that the shell runs MUST return to the prompt. At any other time it MUST end `six`.

#### Scenario: Endless program
- **GIVEN** a shell session that runs an endless loop
- **WHEN** the process gets SIGINT
- **THEN** the shell prints `interrupted` and its prompt

#### Scenario: At the prompt
- **WHEN** the process gets SIGINT while the shell waits for a line
- **THEN** the process ends by the signal

### Requirement: Closing the window ends the run
When the operator closes the window or quits the application, `six` MUST end the run at the next slice, frame or wait for a key, and MUST finish the files it records.

#### Scenario: Program that never reads keys
- **GIVEN** a program in a window that loops without BRK
- **WHEN** the operator closes the window
- **THEN** the process ends, and a `-wav` file is complete
