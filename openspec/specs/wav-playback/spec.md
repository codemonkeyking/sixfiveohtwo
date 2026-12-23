# wav-playback Specification

## Purpose

Plays `.wav` and MP3 files from the file system through the sound device's sample channel, for assembly programs, C programs and the shell user.

## Requirements

### Requirement: WAVPLAY starts a file
WAVPLAY (`$EA73`) SHALL open the file named by the NUL-terminated path at `$0E`/`$0F`, set the sample channel's format and period from it, start it and return. It SHALL replace a file that is playing, and SHALL NOT change the level, the volume or the filter. It SHALL return C=0, or C=1 with an error code in A, its handle closed and the sample channel as it was.

#### Scenario: Missing file
- **WHEN** the path names no file
- **THEN** C=1 and A is `ENOENT`

#### Scenario: No root
- **WHEN** a program run without `-root` calls WAVPLAY
- **THEN** C=1 and A is `ENOSYS`

#### Scenario: Quick start
- **WHEN** a program plays a file whose header has only `fmt ` and `data` chunks
- **THEN** WAVPLAY returns within 5,000 cycles, whatever the file's length

### Requirement: A started file plays to its end
After WAVPLAY returns, the file SHALL play to the end of its data with no further calls, whatever the program does, as long as it runs. The program SHALL need no work area, open handle, timer or interrupt for it.

#### Scenario: Recording played back
- **WHEN** a 440 Hz tone recorded with `-wav` is played with one call
- **THEN** a tone within 0.1% of 440 Hz is heard for the same time

#### Scenario: Busy program
- **WHEN** a program starts a file and then computes for the file's whole length without a pause
- **THEN** the file is heard with no gap

#### Scenario: Bytes after the data
- **WHEN** a file has a chunk after its `data` chunk
- **THEN** that chunk is not heard

#### Scenario: Short file
- **WHEN** the header promises more data than the file holds
- **THEN** what is there is heard and the channel then stops

### Requirement: Accepted files
WAVPLAY SHALL accept RIFF WAVE files that hold PCM (format 1) of 8 or 16 bits, in one or two channels, at 4,000 to 44,100 Hz, and SHALL skip chunks it does not know. A file that does not start with `RIFF` SHALL be played when the sound device accepts it as MP3. Any other file SHALL give C=1 with `EINVAL` (22) in A.

#### Scenario: Extra chunks
- **WHEN** a file has a `LIST` chunk of odd length before its `data` chunk
- **THEN** it plays from the first byte of the data

#### Scenario: Refused files
- **WHEN** a file is text, holds 24-bit samples, floating-point samples or three channels, is a WAVE file with a rate of 48,000 Hz or with MP3 data, or ends before its `data` chunk
- **THEN** C=1, A is 22 and the file is closed

#### Scenario: MP3 file
- **WHEN** the path names an MP3 file, whatever its name ends in
- **THEN** C=0, the handle is free and the file plays to its end

#### Scenario: Refused MP3 file
- **WHEN** the path names an MP3 file at 11,025 Hz
- **THEN** C=1, A is 22, the file is closed and the sample channel is as it was

### Requirement: WAVSTOP ends a file early
WAVSTOP (`$EA76`) SHALL silence the sample channel and drop the file. Calling it when nothing plays SHALL do no harm.

#### Scenario: Stopped halfway
- **WHEN** a program calls WAVSTOP while a file plays
- **THEN** the sound stops at once and control bit 7 reads 0

### Requirement: The entries keep to their memory
The two entries SHALL clobber only A, X, Y, `$00`–`$09`, `IOBUF`, the file device's registers and the sample registers other than the level, and only until they return. `include/kernal.asm` SHALL name them `KWAVPLAY` and `KWAVSTOP` and name the sample registers and their bits.

#### Scenario: Zero page kept
- **WHEN** a program plays a file and stops it
- **THEN** zero page from `$0A` up is unchanged

### Requirement: C can play files
`include/go65.h` SHALL name the sample registers and bind the entries as `k_wavplay`, which returns 0 or the error code, and `k_wavstop`.

#### Scenario: Whistle beside music
- **WHEN** a C program calls `k_wavplay` once and then plays notes on voice 1
- **THEN** both the file and the notes are heard

### Requirement: play plays a file from the shell
`play file` SHALL play the file to its end and return to the prompt. A key SHALL stop it early and SHALL NOT reach the shell. An error SHALL print one line and set a nonzero exit status.

#### Scenario: Played to the end
- **WHEN** the user enters `play tone.wav` for a file of one second
- **THEN** one second of sound is heard and the prompt returns

#### Scenario: Stopped by a key
- **WHEN** the user presses a key while a file plays
- **THEN** the sound stops within a tick and the prompt has no extra character

#### Scenario: Errors
- **WHEN** the user enters `play`, `play none.wav` and `play notes.txt`
- **THEN** the lines are `usage: play file`, `play: none.wav: No such file or directory` and `play: notes.txt: Not a WAV or MP3 file that can be played`

#### Scenario: MP3 from the shell
- **WHEN** the user enters `play tone.mp3` for a file of one second
- **THEN** one second of sound is heard and the prompt returns
