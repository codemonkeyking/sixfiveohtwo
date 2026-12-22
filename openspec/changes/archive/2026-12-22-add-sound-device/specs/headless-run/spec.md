# Spec Delta

## ADDED Requirements

### Requirement: A run can record its sound
With `-wav file.wav`, a run SHALL write its sound to that file as mono 16-bit PCM, covering the run's cycles with silence where no tone is on. The same program, input, `-hz` and `-cycles` MUST give the same bytes. A file that cannot be written MUST be an error naming `-wav`.

#### Scenario: Headless recording
- **WHEN** `go65 -headless -wav out.wav examples/beep.asm` runs
- **THEN** `out.wav` holds the program's notes and no audio device is opened

#### Scenario: Unwritable path
- **WHEN** `-wav` names a file in a directory that does not exist
- **THEN** go65 fails with an error naming `-wav`
