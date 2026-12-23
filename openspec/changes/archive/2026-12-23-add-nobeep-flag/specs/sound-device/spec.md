# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
