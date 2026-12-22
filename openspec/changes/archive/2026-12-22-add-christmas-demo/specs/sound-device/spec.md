# Spec Delta

## MODIFIED Requirements

### Requirement: Tone registers
Slot `$08D0`–`$08DF` SHALL hold two voices. Voice 1 SHALL be `SNDCTL` `$08D0` (bit 0 on) and `SNDPER` `$08D2`/`$08D3` (full wave period in CPU cycles, low byte first). Voice 2 SHALL be `SNDCTL2` `$08D4` and `SNDPER2` `$08D6`/`$08D7`, with the same meaning. Each period SHALL read back as stored and each control register as its bit 0; other bits and addresses SHALL read `$00` and ignore stores.

#### Scenario: Registers read back
- **WHEN** a program stores `$0915` to `SNDPER` and `$FF` to `SNDCTL`
- **THEN** `SNDPER` reads `$0915`, `SNDCTL` reads `$01` and `$08D1` reads `$00`

#### Scenario: Voice 2 reads back
- **WHEN** a program stores `$0737` to `SNDPER2` and `$FF` to `SNDCTL2`
- **THEN** `SNDPER2` reads `$0737`, `SNDCTL2` reads `$01` and `$08D5` reads `$00`
- **AND** `SNDPER` and `SNDCTL` are unchanged

### Requirement: A store to SNDCTL starts or stops the tone
A store to a voice's control register with bit 0 set SHALL start a square wave on that voice at the period now in its period register, from the start of a wave; bit 0 clear SHALL silence that voice. A new period SHALL take effect only at the next such store. A period below 2 SHALL be silent. A store to one voice SHALL NOT change the other.

#### Scenario: Pitch follows the clock
- **WHEN** a tone with period 2325 runs at 1,023,000 Hz
- **THEN** it sounds at 440 Hz for as long as the cycles it stays on

#### Scenario: Period change waits
- **WHEN** a program changes `SNDPER` while the tone is on
- **THEN** the pitch changes only after the next store to `SNDCTL`

#### Scenario: Stopping one voice
- **WHEN** both voices are on and a program stores `$00` to `SNDCTL`
- **THEN** voice 2 sounds on without a break in its wave

### Requirement: The tone ends with the program
Both voices SHALL reset to silence with zeroed registers when a shell program or a monitor GO ends or is stopped, keeping the sound made before that.

#### Scenario: Program leaves the tone on
- **WHEN** a program turns the tone on, runs for a while and returns
- **THEN** that stretch is heard, the tone then stops and `SNDCTL` reads `$00`

#### Scenario: Program leaves both voices on
- **WHEN** a program turns both voices on and returns
- **THEN** both stop, and `SNDCTL` and `SNDCTL2` read `$00`

## ADDED Requirements

### Requirement: The voices mix
The sound SHALL be the sum of the two voices at equal level, without clipping, in window playback and in `-wav` files. A program that uses only voice 1 SHALL produce the same samples as before voice 2 existed.

#### Scenario: Two notes at once
- **WHEN** voice 1 plays period 2325 and voice 2 plays period 1845
- **THEN** each sample is the sum of the samples each voice makes alone

#### Scenario: One voice
- **WHEN** `examples/beep.asm` is recorded with `-wav`
- **THEN** the file's bytes match a recording made before this change
