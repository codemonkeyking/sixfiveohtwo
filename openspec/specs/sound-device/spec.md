# sound-device Specification

## Purpose

Gives programs one square-wave voice through registers on the I/O page, and defines how the host plays and records it.

## Requirements

### Requirement: Tone registers
Slot `$08D0`–`$08DF` SHALL hold `SNDCTL` `$08D0` (bit 0 on) and `SNDPER` `$08D2`/`$08D3` (full wave period in CPU cycles, low byte first). `SNDPER` SHALL read back as stored and `SNDCTL` as its bit 0; other bits and addresses SHALL read `$00` and ignore stores.

#### Scenario: Registers read back
- **WHEN** a program stores `$0915` to `SNDPER` and `$FF` to `SNDCTL`
- **THEN** `SNDPER` reads `$0915`, `SNDCTL` reads `$01` and `$08D1` reads `$00`

### Requirement: A store to SNDCTL starts or stops the tone
A store with bit 0 set SHALL start a square wave at the period now in `SNDPER`, from the start of a wave; bit 0 clear SHALL silence it. A new period SHALL take effect only at the next such store. A period below 2 SHALL be silent.

#### Scenario: Pitch follows the clock
- **WHEN** a tone with period 2325 runs at 1,023,000 Hz
- **THEN** it sounds at 440 Hz for as long as the cycles it stays on

#### Scenario: Period change waits
- **WHEN** a program changes `SNDPER` while the tone is on
- **THEN** the pitch changes only after the next store to `SNDCTL`

### Requirement: The tone ends with the program
The device SHALL reset to silence with zeroed registers when a shell program or a monitor GO ends or is stopped, keeping the sound made before that.

#### Scenario: Program leaves the tone on
- **WHEN** a program turns the tone on, runs for a while and returns
- **THEN** that stretch is heard, the tone then stops and `SNDCTL` reads `$00`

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
