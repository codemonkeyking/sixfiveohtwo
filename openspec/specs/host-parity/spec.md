# host-parity Specification

## Purpose

Keeps the Go and Rust versions of the host interchangeable while both exist, so that each part of the port is shown to be right before the Go part is removed.

## Requirements

### Requirement: Both processors execute alike
Given the same registers, flags, memory and cycle total, the Rust processor MUST end every one of the 256 opcode bytes in the same state as the Go processor, cycle total included.

#### Scenario: Legal opcode
- **GIVEN** both processors in the same state
- **WHEN** each executes `$7D $FF $20` with decimal mode set
- **THEN** registers, flags, memory, program counter and cycle total are equal

#### Scenario: Undocumented opcode
- **WHEN** each is given `$02`
- **THEN** both refuse it with the same error text
- **AND** neither processor has changed

### Requirement: Both processors use memory alike
The Rust processor MUST make the same loads and stores as the Go processor, in the same order, and a device MUST see the same cycle total at each of them.

#### Scenario: Device sees a store
- **GIVEN** a device that records each access with the cycle total
- **WHEN** both processors execute `$EE $00 $20`
- **THEN** the two records are equal

### Requirement: Both processors stop alike
A run from memory MUST end after the same instruction and for the same reason in both: return, BRK, unknown opcode, break, pause, halt, slice or limit. An interrupt MUST be taken before the same instruction.

#### Scenario: Interrupt during a run
- **GIVEN** a device that holds the IRQ line from a set cycle on
- **WHEN** both processors run the same program
- **THEN** both take the interrupt at the same program counter and cycle total

#### Scenario: Instruction limit
- **WHEN** both run an endless loop with a limit of 1,000 instructions
- **THEN** both stop for the limit in the same state

### Requirement: Both processors give the same texts
State lines, listings, parsed hex bytes and error messages MUST be the same, byte for byte.

#### Scenario: Listing across the end of memory
- **WHEN** both list `$FFFE` to `$0001`
- **THEN** the lines are equal

### Requirement: The Rust processor passes the functional test
Klaus Dormann's 6502 functional test MUST reach its success address on the Rust processor, decimal tests included, with the same instruction count and cycle total as on the Go processor.

#### Scenario: Functional test
- **WHEN** the functional test runs on both
- **THEN** both stop at `$3469`
- **AND** their instruction counts and cycle totals are equal

### Requirement: A difference is reported so it can be repeated
The parity check MUST fail when the two versions differ, and MUST name the first input that differs with both results. The same command MUST always test the same inputs.

#### Scenario: One flag wrong
- **GIVEN** a Rust processor that sets V wrongly in one decimal subtraction
- **WHEN** the parity check runs
- **THEN** it fails, and prints the case number, the opcode and both end states

#### Scenario: One side does not run
- **WHEN** either version fails to build, or ends early
- **THEN** the check fails

### Requirement: The shipped program stays complete
While parts of the host exist only in Go, `go65` MUST keep every feature it has.

#### Scenario: After the processor is ported
- **WHEN** a user runs `go65` as before
- **THEN** its options, output and window are unchanged

### Requirement: Both assemblers build the same program
Given the same source, both assemblers MUST write the same bytes to the same addresses and return the same origin and overlay segments.

#### Scenario: Every source in the repository
- **WHEN** both assemble each `.asm` file in the repository
- **THEN** memory, origin and segments are equal for every file

### Requirement: Both assemblers refuse the same source
A source that one assembler refuses MUST be refused by the other with the same error text, and both MUST leave memory as it was.

#### Scenario: Damaged source
- **WHEN** both assemble the same copy of an example with one character changed
- **THEN** both succeed with the same memory, or both fail with the same text

#### Scenario: Include that is not there
- **WHEN** both assemble a file that includes a missing file
- **THEN** the error texts are equal

### Requirement: Both hosts draw the same picture
For the same text bank and hires banks, both MUST give the same terminal text, plain text, cells and glyphs, and a picture of the same size in which every pixel is equal.

#### Scenario: Blended hires page
- **GIVEN** a palette with random alphas and two hires banks with random contents
- **WHEN** both draw the screen
- **THEN** every pixel is equal

### Requirement: Both hosts make the same samples
Given the same register stores, blocks and sample files at the same cycles, both sound devices MUST make the same samples, and their recorded `.wav` files MUST be equal byte for byte. Both MUST tell a program the same bytes left and the same busy bit at every cycle.

#### Scenario: Every feature at once
- **WHEN** both play three voices with sync, ring modulation, noise, filter and room beside a stereo sample file
- **THEN** every sample is equal

#### Scenario: Recording
- **WHEN** both write the same sound to a `.wav` file
- **THEN** the two files have the same bytes

### Requirement: Both hosts take the same MP3 files
Both MUST accept and refuse the same MP3 files with the same error text, and MUST find the same rate and length in an accepted one.

#### Scenario: Damaged file
- **WHEN** both open the same copy of an MP3 file with some bytes changed
- **THEN** both refuse it, or both find the same rate and length

### Requirement: Both hosts decode MP3 files alike
The decoded samples of an undamaged MP3 file MUST be no more than 2 steps of 32,768 apart for a mono file, and no more than 100 for a stereo one. The Rust decoder MUST be within 2 steps of ffmpeg for both.

#### Scenario: Mono file
- **WHEN** both decode the train whistle of `xmas`
- **THEN** no sample differs by more than 2

### Requirement: Both computers start alike
A new computer MUST have the same main memory, aux banks, registers and device registers in both versions.

#### Scenario: Power-on
- **WHEN** both create a computer
- **THEN** all 64 KiB of main memory and the three aux banks are equal

### Requirement: Both computers run programs alike
The same program from the same state MUST leave the same registers, cycle total, main memory and aux banks in both, and MUST stop at the same place for the same reason.

#### Scenario: Example program
- **WHEN** both run `examples/orbits.asm` for the same number of frames
- **THEN** registers, cycles, memory and all aux banks are equal after each frame

#### Scenario: Kernal entry
- **WHEN** both call the same kernal entry with the same random registers, zero page and banks
- **THEN** the two machines are equal when it returns

### Requirement: Both computers have the same devices
A load or store of any address in the I/O page MUST give the same value and the same effects in both, at the same cycle total.

#### Scenario: Random register traffic
- **WHEN** both get the same random loads and stores in the I/O page
- **THEN** every loaded value is equal
- **AND** memory, aux banks, cycle total and halted state are equal

#### Scenario: Picture changed
- **WHEN** a store or a memory-manager command changes the text page, the palette or a hires page
- **THEN** both report that the picture changed, and neither reports it otherwise

### Requirement: Both hosts serve the same files
Given equal roots and the same operations, both hosts MUST give the same results, error numbers, names and bytes, and MUST leave equal roots.

#### Scenario: Random operations
- **GIVEN** two copies of a root with files, directories and symlinks
- **WHEN** both hosts get the same random opens, reads, writes, seeks, renames, removals, redirects and pipes
- **THEN** every result is equal
- **AND** the two roots hold the same files with the same contents

#### Scenario: Symlink out of the root
- **GIVEN** a symlink in the root to a file outside it
- **WHEN** a program opens it
- **THEN** both refuse it with `EACCES`

### Requirement: Both hosts load the same programs
For the same source or binary in the root, both hosts MUST hand the shell the same image, or refuse it with the same error number and text.

#### Scenario: Program that writes OS memory
- **WHEN** both are asked to run a source whose origin is `$0400`
- **THEN** both refuse it with the same text

### Requirement: Both hosts run sessions alike
The same keys typed into a session with an equal root MUST give the same output, the same screen, and equal registers, cycle totals, memory and aux banks.

#### Scenario: Shell session
- **WHEN** both boot the shell and get lines that list, copy, pipe, redirect and run programs
- **THEN** output, screen, machine and root are equal after each line

#### Scenario: Monitor session
- **WHEN** both get the same monitor commands
- **THEN** output and machine are equal after each command

### Requirement: Both hosts compile C alike
The same C source and toolchain MUST give the same image or the same error text in both. An entry of the compile cache that one host wrote MUST be usable by the other.

#### Scenario: Shared cache
- **GIVEN** a C program that the Go host compiled and saved
- **WHEN** the Rust host compiles it with the same cache directory
- **THEN** it takes the saved image and runs no compiler

#### Scenario: Include outside the root
- **WHEN** both compile a source that includes a file outside the mounted root
- **THEN** both refuse it with the same text

### Requirement: Both programs run alike without a window
Given the same options, environment, input and files, both `go65` programs MUST end with the same exit code, standard output and error text, and MUST leave equal files.

#### Scenario: Example that never ends
- **WHEN** both run `-headless -cycles 5000000` with the same example
- **THEN** the printed pages are equal

#### Scenario: Shell session
- **WHEN** both mount equal roots with `-root` and get the same lines
- **THEN** output and roots are equal

#### Scenario: Bad option
- **WHEN** both get an option they do not have, or a value that is no number
- **THEN** both print the same text and help and exit with 1

### Requirement: Both programs record alike
For the same run, both MUST write the same `-wav` file byte for byte and screenshots of the same size with equal decoded pixels, and MUST give ffmpeg the same options, frames and sound.

#### Scenario: Example with sound
- **WHEN** both run the same example with `-wav`, `-video` and `-screenshot`
- **THEN** the WAV files, the frames and the decoded pixels are equal

#### Scenario: Color with alpha
- **GIVEN** a program that gives a palette entry an alpha of 128
- **WHEN** both take a screenshot of the text page
- **THEN** the decoded pixels are equal, alpha included

### Requirement: Ctrl+C stops the program that the shell runs
SIGINT during a program that the shell runs MUST return to the prompt in both. At any other time it MUST end `go65`.

#### Scenario: Endless program
- **GIVEN** a shell session that runs an endless loop
- **WHEN** the process gets SIGINT
- **THEN** the shell prints `interrupted` and its prompt

#### Scenario: At the prompt
- **WHEN** the process gets SIGINT while the shell waits for a line
- **THEN** the process ends by the signal

### Requirement: Both programs have a window
Where the Go program opens a window, the Rust program MUST open one with the same characters, colors, bitmap pixels and title, and the same key bytes. The font, the size of the window and the scaling MAY differ. When no window can be opened, it MUST use the terminal.

#### Scenario: Text page
- **GIVEN** text bank glyph `$0400` is `$41` and text bank color `$0B80` is `$17`
- **WHEN** the Rust window paints
- **THEN** the first cell shows `A` in palette color 1 on palette color 7

#### Scenario: Editing keys
- **WHEN** the Rust window receives Escape, Backspace, an arrow, Page Up, Insert, Tab, Ctrl+F or Ctrl+D
- **THEN** the program reads the same byte as from the Go window

#### Scenario: Startup screen
- **WHEN** the Rust program boots the shell in a window with a root that has `/bin/splash.asm`
- **THEN** the screen runs once before the first line of the operator
- **AND** with `-nosplash` it does not run

#### Scenario: No display
- **WHEN** no window can be opened
- **THEN** the run goes on in the terminal

### Requirement: The Rust window draws sharp text
The Rust window MUST draw the characters of the text page from an outline font at the resolution of the display, and keep the shape of the text page and of the bitmap when its size changes.

#### Scenario: Display with two pixels to a point
- **WHEN** the window opens on it
- **THEN** each character is drawn in a cell of 16×32 pixels, not enlarged from a smaller one

#### Scenario: Wide window
- **WHEN** the operator makes the window wider than the picture
- **THEN** the picture stays centered with black beside it

### Requirement: Closing the Rust window ends the run
When the operator closes the window or quits the application, the Rust program MUST end the run at the next slice, frame or wait for a key, and MUST finish the files it records.

#### Scenario: Program that never reads keys
- **GIVEN** a program in a window that loops without BRK
- **WHEN** the operator closes the window
- **THEN** the process ends, and a `-wav` file is complete

### Requirement: Ctrl+C in the Rust window
Ctrl+C in the window MUST stop a program that the shell runs, and MUST close the window at any other time.

#### Scenario: Endless program
- **GIVEN** a shell in the window that runs an endless loop
- **WHEN** the operator types Ctrl+C
- **THEN** the shell prints `interrupted` and its prompt

#### Scenario: At the prompt
- **WHEN** the operator types Ctrl+C at the prompt
- **THEN** the program ends

### Requirement: Both programs are heard
A run with a window MUST play its sound on the default output in the Rust program too, with no silence added inside a sound and no change to the output's sample rate. If there is no output, the run MUST go on after one warning. Headless runs MUST NOT open one.

#### Scenario: Song
- **WHEN** a window run plays a steady tone for a minute, with one frame a second 50 ms late
- **THEN** there is no silence in the tone

#### Scenario: Output with another rate
- **GIVEN** an output that runs at 48,000 samples a second
- **WHEN** a tone of 1,000 Hz is played
- **THEN** the output gets a tone of 1,000 Hz with the same loudness

### Requirement: Both hosts pass the same features
Every scenario under `features/` MUST pass on the Go host and on the Rust host. A step that a runner does not know MUST fail its scenario.

#### Scenario: All features
- **WHEN** `make bdd` and `make rust` run
- **THEN** both run the same number of scenarios and exit with 0

#### Scenario: Failing step
- **WHEN** a step does not hold on the Rust host
- **THEN** `make rust` exits non-zero and names the file, the scenario and the step

### Requirement: Both runners read the features alike
The two runners MUST take the same scenarios, steps and doc strings from the feature files.

#### Scenario: Outline
- **GIVEN** a scenario outline with a background and an example whose cell holds `\n`
- **WHEN** both runners read it
- **THEN** both have the same steps with the same text

#### Scenario: Unknown line
- **WHEN** a feature file holds a line that the Rust runner does not know
- **THEN** the run fails and names the file and the line
