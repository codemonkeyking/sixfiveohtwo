# sound-device Specification

## Purpose

Gives programs three voices with waveforms, envelopes and a filter through registers on the I/O page, and defines how the host plays and records it.

## Requirements

### Requirement: The tone ends with the program
All voices SHALL reset to silence, and all sound registers to their power-on values, when a shell program or a monitor GO ends or is stopped, keeping the sound made before that.

#### Scenario: Program leaves the tone on
- **WHEN** a program turns the tone on, runs for a while and returns
- **THEN** that stretch is heard, the tone then stops and `SNDCTL` reads `$00`

#### Scenario: Program leaves both voices on
- **WHEN** a program turns voices 1 and 2 on and returns
- **THEN** both stop, and `SNDCTL` and `SNDCTL2` read `$00`

#### Scenario: Program changes the setup
- **WHEN** a program sets the volume to 3, routes a voice to the filter and returns
- **THEN** the next program finds volume 15 and filter control 0

### Requirement: Window runs are audible
A run with a window SHALL play the tone on the host's default audio output. If no audio output can be opened, the run SHALL continue silently after one warning. Headless runs SHALL NOT open audio.

#### Scenario: No audio device
- **WHEN** a window run turns a tone on and audio cannot be opened
- **THEN** one warning is printed and the program runs to its end

### Requirement: Sound duration follows CPU cycles
Sound SHALL last as long as the cycles it is on for, divided by the clock rate. Time the processor spends waiting for a key adds no sound.

#### Scenario: Timed note
- **WHEN** a program turns a tone on, halts on the timer for one second of cycles and turns it off
- **THEN** one second of tone is produced

### Requirement: The machine beeps at power-on
Booting into the monitor or the OS shell SHALL sound one tone of period 1092 for 6 jiffies (about 937 Hz for 0.1 s at 1,023,000 Hz), then leave the device silent and the processor registers unchanged, unless `go65` is launched with `-nobeep`. A `.asm` file run SHALL NOT beep.

#### Scenario: Monitor boot
- **WHEN** `go65 -headless -wav out.wav` starts the monitor
- **THEN** `out.wav` starts with the 0.1 s beep

#### Scenario: Shell boot, then mon
- **WHEN** the shell boots with `-root` and the user later runs `mon`
- **THEN** only the boot beeps

#### Scenario: File run
- **WHEN** `go65 -wav out.wav file.asm` runs a silent program
- **THEN** `out.wav` holds no tone

### Requirement: The power-on beep can be turned off
With `-nobeep`, `go65` SHALL boot into the monitor or the OS shell without the power-on beep, with or without a window. Sound that programs make SHALL be unaffected.

#### Scenario: Silent monitor boot
- **WHEN** `go65 -headless -nobeep -wav out.wav` starts the monitor and the session ends
- **THEN** `out.wav` holds no tone

#### Scenario: Silent shell boot in a window
- **WHEN** `go65 -nobeep -root dir` boots the shell in a window
- **THEN** no beep is played

#### Scenario: Program sound is kept
- **WHEN** the shell boots with `-nobeep` and runs a program that sounds a tone for 0.1 s
- **THEN** the recording holds that tone and no other

#### Scenario: File run
- **WHEN** `go65 -nobeep file.asm` runs a program
- **THEN** it runs as it does without the flag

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

### Requirement: Sound registers
Voices 1, 2 and 3 SHALL have their registers at `$0900`, `$0910` and `$0920`: `+0` control, `+1` pulse width, `+2`/`+3` period (low byte first), `+4` attack and decay, `+5` sustain and release. The shared registers SHALL be `$0930` volume, `$0931` filter control, `$0932`/`$0933` cutoff period, `$0934` resonance and `$0935` room. Each SHALL read back as stored, volume and resonance as their low four bits. Other addresses in `$0900`–`$093F` SHALL read `$00` and ignore stores.

#### Scenario: Registers read back
- **WHEN** a program stores `$0915` to voice 2's period and `$FF` to `$0930` and `$0936`
- **THEN** `$0912` reads `$15`, `$0913` reads `$09`, `$0930` reads `$0F` and `$0936` reads `$00`
- **AND** the registers of voices 1 and 3 are unchanged

#### Scenario: The old slot is free
- **WHEN** a program stores `$FF` to each of `$08D0`–`$08DF`
- **THEN** each reads `$00` and no sound is made

### Requirement: Power-on values
At reset the volume and the sample level SHALL be 15, each pulse width `$80` and each sustain/release register `$F0`; every other sound register SHALL be 0. A program SHALL need only a period and a control store to be heard.

#### Scenario: Shortest tone
- **WHEN** a program that has set no other sound register stores 2325 to voice 1's period and `$41` to its control register
- **THEN** a square wave of 440 Hz sounds at 1,023,000 Hz

### Requirement: Period sets the pitch
A voice's period SHALL be the length of one wave in CPU cycles. A new period SHALL take effect at once and continue the wave from where it is. A voice whose period is below 2 SHALL be silent.

#### Scenario: Pitch slides
- **WHEN** a program changes the period of a sounding voice
- **THEN** the pitch changes with no store to the control register and no restart of the wave or the envelope

### Requirement: Waveforms
Control bits 4, 5, 6 and 7 SHALL select triangle, sawtooth, pulse and noise. The pulse SHALL be high for width/256 of each wave. Noise SHALL take a new pseudo-random level 16 times a period, in the same sequence on every run. With several bits set the levels SHALL be combined with a bitwise AND, and with none the voice SHALL be silent.

#### Scenario: Pulse width
- **WHEN** a voice plays a pulse with width `$40`
- **THEN** it is high for a quarter of each wave

#### Scenario: Noise repeats exactly
- **WHEN** a program that plays noise is recorded twice
- **THEN** both recordings have the same bytes

### Requirement: Envelopes shape each note
Setting control bit 0 (gate) SHALL raise the voice's level from where it is to full over the attack time, then lower it over the decay time to sustain/15 of full, and hold it there. Clearing the bit SHALL lower it to silence over the release time. Attack SHALL be linear; decay and release SHALL slow down as the level falls. A store that leaves the gate bit as it was SHALL NOT restart the envelope.

#### Scenario: A note fades
- **WHEN** a held note's gate is cleared with release 8 and its waveform bit still set
- **THEN** its level falls without a jump and is exactly silent after about 300 ms

#### Scenario: Repeated note
- **WHEN** a program clears and sets the gate of a sounding voice within 10 cycles
- **THEN** the envelope attacks again from the level it had, with no silence between

### Requirement: Envelope times
Attack values 0–15 SHALL take 2, 8, 16, 24, 38, 56, 68, 80, 100, 250, 500, 800, 1000, 3000, 5000 and 8000 ms from silence to full, within 5% at 1,023,000 Hz. Decay and release values SHALL take three times as long from full to silence. The times SHALL be counted in CPU cycles.

#### Scenario: Clock rate
- **WHEN** the same program runs with `-hz` doubled
- **THEN** its envelopes take half the time, as its notes do

### Requirement: Sync, ring modulation and test
Voices 1, 2 and 3 SHALL take voices 3, 1 and 2 as their source. Control bit 1 SHALL restart the voice's wave each time its source starts a wave. Bit 2 SHALL invert the voice's triangle while its source is in the second half of its wave. Bit 3 SHALL hold the wave at its start and reset the noise sequence until it is cleared. Each source SHALL work while its own voice is silent.

#### Scenario: Synced voice
- **WHEN** voice 2 has sync on and a period that is not a fraction of voice 1's
- **THEN** voice 2's output repeats with voice 1's period

#### Scenario: Ring modulation
- **WHEN** voice 1 plays a triangle with ring modulation from a gated-off voice 3
- **THEN** its output holds the sum and difference of the two frequencies

### Requirement: Filter
Filter control bits 0–2 SHALL send voices 1–3 through one filter, and bits 4, 5 and 6 SHALL add its low-, band- and high-pass outputs to the sound. A voice sent to the filter with none of these on SHALL be silent. The cutoff register SHALL be the period in cycles of the cutoff frequency, so a note's period puts the cutoff at that note. The slope SHALL be 12 dB an octave for low and high pass. Higher resonance SHALL raise the level at the cutoff.

#### Scenario: Low pass
- **WHEN** voice 1 goes through the low-pass output with resonance 0
- **THEN** a tone three octaves below the cutoff keeps its level within 1 dB
- **AND** a tone three octaves above it loses at least 30 dB

#### Scenario: Voice beside the filter
- **WHEN** voice 1 is sent to the filter and voice 2 is not
- **THEN** voice 2 sounds as it does with the filter unused

### Requirement: Volume and voice 3 mute
The volume register SHALL scale the whole sound from silence at 0 to full at 15, and take effect at once. Filter control bit 7 SHALL silence voice 3 unless it goes through the filter, and leave it running as a source for sync and ring modulation.

#### Scenario: Half volume
- **WHEN** a program changes the volume from 14 to 7 during a held note
- **THEN** the samples after it are half as large as they would have been, within rounding

### Requirement: Room
The high four bits of the room register SHALL set how long the room rings, from 0.3 s at 0 to 8 s at 15 for low tones to fall by 60 dB, with high tones fading sooner. The low four bits SHALL set how loud it is beside the direct sound, from off at 0. The direct sound SHALL NOT change. The time SHALL be real time, not CPU cycles.

#### Scenario: A room rings on
- **WHEN** a 200 Hz tone stops at once in a room set to `$CF` (4.2 s)
- **THEN** the sound goes on without a break and is 60 dB down after 4.2 s, within a fifth
- **AND** it ends in exact silence

#### Scenario: No room
- **WHEN** the low four bits are 0
- **THEN** the samples are the same as without the register

### Requirement: Playback without gaps
A window run of a program that keeps up with its clock SHALL play the sound that `-wav` records, with no added silence inside a sound.

#### Scenario: Carols live
- **WHEN** `carols` runs in a window for a whole song
- **THEN** the speaker queue never runs empty while a voice sounds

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
