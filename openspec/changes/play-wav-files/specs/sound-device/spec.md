# Spec Delta

## ADDED Requirements

### Requirement: Sample registers
The sample channel SHALL have its registers at `$0940`: `+0` control, `+1` level, `+2`/`+3` period, `+4`/`+5` block address, `+6`/`+7` block length, `+8` command, `+9`/`+A` queued block bytes left, `+B` file handle and `+C`–`+F` file length, low bytes first. Control SHALL keep bits 0 (run), 1 (16-bit) and 2 (stereo), and level its low four bits. Loading `+9` SHALL capture `+A`. Stores to `+9` and `+A` SHALL be ignored.

#### Scenario: Registers read back
- **WHEN** a program stores `$FF` to each of `$0940`–`$0947` and `$0949`–`$094F`
- **THEN** `$0940` reads `$07`, `$0941` reads `$0F`, `$0942`–`$0947` and `$094B`–`$094F` read `$FF`, and `$0949` and `$094A` read `$00`

### Requirement: A program can see whether samples play
Control bit 7 SHALL read 1 while any queued or file sample is still to be heard, and 0 otherwise. Stores SHALL NOT change it.

#### Scenario: End of a sound
- **WHEN** a program plays one second of samples and loads the control register just before and just after that second ends
- **THEN** bit 7 reads 1 and then 0

### Requirement: The device plays an open file by itself
Storing 3 to the command register SHALL take over the open file whose handle is in `+B` and play its bytes from the current position, up to the file length register or the end of the file. The handle SHALL be free at once. The file SHALL replace anything queued. A bad handle, a directory or a `/dev` entry SHALL be refused with `$FF`, changing nothing.

#### Scenario: Plays without the program
- **WHEN** a program gives the device a 44,100 Hz 16-bit stereo file of 10 seconds and never touches the sound device again
- **THEN** all 10 seconds are heard with no gap

#### Scenario: Handle comes back
- **WHEN** a program gives the device a file and then opens four others
- **THEN** all four open and the file plays on

#### Scenario: Block while a file plays
- **WHEN** a program queues a block while a file plays
- **THEN** the command register reads `$FF` and the file plays on

### Requirement: Playing costs the program nothing
While samples play, the device SHALL add no CPU cycles, raise no interrupt, and change no CPU register, main memory, aux bank, timer or file device register.

#### Scenario: Animation beside a file
- **WHEN** a program that draws on each timer tick runs once with a file playing and once with none
- **THEN** every frame after the start comes the same number of cycles apart in both runs, with the same picture

### Requirement: A program queues samples in blocks
Storing 1 to the command register SHALL copy the block from main memory to the end of an 8,192-byte queue before the next instruction, adding no cycles and changing no CPU register, whatever the soft switches say. Storing 2 SHALL empty the queue and drop a playing file. The command register SHALL then read `$00`, or `$FF` when the block does not fit or the command is unknown, and nothing changes.

#### Scenario: Block queued
- **WHEN** a program queues 256 bytes with the channel stopped and then overwrites them in memory
- **THEN** the bytes left read 256
- **AND** the old bytes are heard once the channel runs

#### Scenario: Queue full
- **WHEN** 8,000 bytes are queued and a program queues 256 more
- **THEN** the command register reads `$FF` and the bytes left stay 8,000

### Requirement: Samples follow CPU cycles
While control bit 0 is set, the channel SHALL take one sample each period, counted in 1/256 of a CPU cycle. Clearing the bit SHALL hold the queue in place and make the channel silent. A period of 0 SHALL do the same. The bytes left and the playing bit SHALL be exact at every cycle, whether or not anyone hears the run.

#### Scenario: Rate
- **WHEN** 1,000 8-bit mono bytes play with period `$5CC8` (92.78 cycles, 11,026 Hz)
- **THEN** the queue is empty 92,782 cycles later, and not 100 cycles before that

#### Scenario: Recorded twice
- **WHEN** a program that plays samples is recorded twice with `-wav`
- **THEN** both recordings have the same bytes

#### Scenario: Paused
- **WHEN** a program clears the run bit, waits and sets it again
- **THEN** the bytes left did not change in between and the sound goes on from there

### Requirement: Sample formats
Samples SHALL be unsigned 8-bit bytes, or signed 16-bit values with the low byte first when control bit 1 is set. With bit 2 set each sample SHALL be a left and a right value, heard as their average. A sample split between two blocks SHALL be joined.

#### Scenario: Stereo
- **WHEN** a 16-bit stereo block holds a tone on the left and silence on the right
- **THEN** the tone is heard at half its level

#### Scenario: Split sample
- **WHEN** a 16-bit sound is queued in blocks of 255 bytes
- **THEN** it sounds the same as in blocks of 256

### Requirement: An empty queue is silent
When the queue runs out the channel SHALL be exactly silent. A block queued after that SHALL start to play at once, with no samples skipped.

#### Scenario: Late block
- **WHEN** a program queues a block 10,000 cycles after the queue ran out
- **THEN** those cycles are silent and the whole block is heard after them

### Requirement: Samples mix with the voices
Samples SHALL be added to the three voices and follow the volume and the room. The level register SHALL scale them from silence at 0 to the full output range at 15, which is four times the level of one voice. Filter control bit 3 SHALL send them through the filter instead.

#### Scenario: Full level alone
- **WHEN** a full-scale 16-bit tone plays at level 15 and volume 15 with no voice on
- **THEN** its peak in the recording is within 2% of the tone's own

#### Scenario: Through the filter
- **WHEN** filter control is `$18` and a sampled tone three octaves above the cutoff plays
- **THEN** it loses at least 30 dB
- **AND** a voice that is not routed to the filter keeps its level

### Requirement: Samples end with the program
When a shell program or a monitor GO ends or is stopped, the queue SHALL be emptied, a playing file dropped, and the sample registers SHALL return to their power-on values.

#### Scenario: Program returns early
- **WHEN** a program queues a second of sound and returns at once
- **THEN** the sound stops there and the next program finds 0 bytes left and the run bit clear

## MODIFIED Requirements

### Requirement: Power-on values
At reset the volume and the sample level SHALL be 15, each pulse width `$80` and each sustain/release register `$F0`; every other sound register SHALL be 0. A program SHALL need only a period and a control store to be heard.

#### Scenario: Shortest tone
- **WHEN** a program that has set no other sound register stores 2325 to voice 1's period and `$41` to its control register
- **THEN** a square wave of 440 Hz sounds at 1,023,000 Hz

### Requirement: The voices mix
The sound SHALL be the sum of the three voices at equal level and the sample channel, in window playback and in `-wav` files. Three voices at full level SHALL NOT clip without the filter or samples; a sound beyond the sample range SHALL be limited, not wrap.

#### Scenario: Two notes at once
- **WHEN** voice 1 plays period 2325 and voice 2 plays period 1845, both past the filter
- **THEN** each sample is the sum of the samples each voice makes alone, within rounding

#### Scenario: One voice
- **WHEN** `examples/beep.asm` is recorded with `-wav`
- **THEN** its notes are 440, 554 and 659 Hz for 250 ms each

#### Scenario: Voices over a loud sample
- **WHEN** three voices at full level play beside a full-scale sample at level 15
- **THEN** the peaks stay at the end of the range and never change sign
