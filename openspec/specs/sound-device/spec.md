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
Booting into the monitor or the OS shell SHALL sound one tone of period 1092 for 6 jiffies (about 937 Hz for 0.1 s at 1,023,000 Hz), then leave the device silent and the processor registers unchanged. A `.asm` file run SHALL NOT beep.

#### Scenario: Monitor boot
- **WHEN** `go65 -headless -wav out.wav` starts the monitor
- **THEN** `out.wav` starts with the 0.1 s beep

#### Scenario: Shell boot, then mon
- **WHEN** the shell boots with `-root` and the user later runs `mon`
- **THEN** only the boot beeps

#### Scenario: File run
- **WHEN** `go65 -wav out.wav file.asm` runs a silent program
- **THEN** `out.wav` holds no tone

### Requirement: The voices mix
The sound SHALL be the sum of the three voices at equal level, in window playback and in `-wav` files. Three voices at full level SHALL NOT clip without the filter; a filtered sound beyond the sample range SHALL be limited, not wrap.

#### Scenario: Two notes at once
- **WHEN** voice 1 plays period 2325 and voice 2 plays period 1845, both past the filter
- **THEN** each sample is the sum of the samples each voice makes alone, within rounding

#### Scenario: One voice
- **WHEN** `examples/beep.asm` is recorded with `-wav`
- **THEN** its notes are 440, 554 and 659 Hz for 250 ms each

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
At reset the volume SHALL be 15, each pulse width `$80` and each sustain/release register `$F0`; every other sound register SHALL be 0. A program SHALL need only a period and a control store to be heard.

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
