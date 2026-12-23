# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
