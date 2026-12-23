# Spec Delta

## MODIFIED Requirements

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
