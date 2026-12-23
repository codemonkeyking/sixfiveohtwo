# Spec Delta

## ADDED Requirements

### Requirement: The device plays an MP3 file by itself
Command 4 SHALL take the open file named by the handle register, set control to run, 16-bit and stereo, set the period from the file's sample rate, and play the whole file from its first frame, whatever the handle's position. It SHALL replace what the channel was playing. The handle SHALL be free at once, and the program SHALL need to do nothing more. The file length register SHALL be ignored.

#### Scenario: Whole file heard
- **WHEN** a program stores 4 to the command register for an MP3 of a 1,000 Hz tone of one second and then computes without a pause
- **THEN** a tone within 0.1% of 1,000 Hz is heard for one second, within 0.15 s, with no gap

#### Scenario: Format set by the device
- **WHEN** the file's rate is 22,050 Hz
- **THEN** control reads `$87` while it plays and the period is 11,877

#### Scenario: Position ignored
- **WHEN** the program has read 12 bytes of the file before the command
- **THEN** the file is heard from its start

### Requirement: MP3 files sound as they were recorded
The sound SHALL be what a standard decoder makes of the file, within rounding. A mono file SHALL be heard at the level it was recorded.

#### Scenario: Same as another decoder
- **WHEN** a 22,050 Hz file of noise, some of whose frames have padding, is decoded
- **THEN** no sample is more than 2 of 65,536 levels from what ffmpeg decodes

### Requirement: Accepted MP3 files
The device SHALL accept MPEG-1 and MPEG-2 Layer III files at 16,000, 22,050, 24,000, 32,000, 44,100 and 48,000 Hz, in one or two channels, at constant or variable bit rate. It SHALL skip ID3 tags before the first frame and ignore what follows the last one. For any other file the command register SHALL read `$FF`, the file SHALL be closed, and the channel, its format and its period SHALL stay as they were.

#### Scenario: Tags
- **WHEN** a file has an ID3v2 tag with a picture before its frames and an ID3v1 tag after them
- **THEN** it plays for the length of its frames

#### Scenario: Refused files
- **WHEN** a file is text, is empty, holds only a tag, is Layer II, has a rate of 11,025 Hz, or only has a frame's first bytes somewhere in its middle
- **THEN** the command register reads `$FF` and a sound that was playing goes on

#### Scenario: Bad handle
- **WHEN** the handle is not an open file
- **THEN** the command register reads `$FF`

### Requirement: The length of an MP3 file is known when it starts
The playing bit SHALL read 1 from the command until the last sample of the file's last whole frame is over, exact to the cycle and whether or not anyone hears the run. The queued bytes left SHALL read 0 while the file plays, and a block SHALL be refused, as for any file.

#### Scenario: Variable bit rate
- **WHEN** a variable bit rate file of 100 frames at 44,100 Hz is started with nobody listening
- **THEN** the playing bit reads 1 for 115,200 sample periods and then 0

#### Scenario: Cut short
- **WHEN** the file ends in the middle of a frame
- **THEN** the whole frames before it are heard and the playing bit then reads 0

#### Scenario: Damaged frame
- **WHEN** the data inside a frame cannot be decoded
- **THEN** the rest is silent, the playing bit still ends on time, and the simulator keeps running

### Requirement: MP3 recordings repeat
Two recordings of the same run on the same computer SHALL be the same byte for byte while an MP3 file plays.

#### Scenario: Recorded twice
- **WHEN** a program that plays an MP3 file is recorded twice with `-wav`
- **THEN** the two recordings have the same bytes
