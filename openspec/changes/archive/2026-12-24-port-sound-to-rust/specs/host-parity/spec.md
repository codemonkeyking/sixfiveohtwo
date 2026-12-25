# Spec Delta

## ADDED Requirements

### Requirement: Both hosts make the same samples
Given the same register stores, blocks and sample files at the same cycles, both sound devices MUST make the same samples, and their recorded `.wav` files MUST be equal byte for byte. Both MUST tell a program the same bytes left and the same busy bit at every cycle.

#### Scenario: Every feature at once
- **WHEN** both play three voices with sync, ring modulation, noise, filter and room beside a stereo sample file
- **THEN** every sample is equal

#### Scenario: Recording
- **WHEN** both write the same sound to a `.wav` file
- **THEN** the two files have the same bytes

### Requirement: Both hosts take the same MP3 files
Both MUST accept and refuse the same MP3 files with the same error text, and MUST find the same rate and length in an accepted one.

#### Scenario: Damaged file
- **WHEN** both open the same copy of an MP3 file with some bytes changed
- **THEN** both refuse it, or both find the same rate and length

### Requirement: Both hosts decode MP3 files alike
The decoded samples of an undamaged MP3 file MUST be no more than 2 steps of 32,768 apart for a mono file, and no more than 100 for a stereo one. The Rust decoder MUST be within 2 steps of ffmpeg for both.

#### Scenario: Mono file
- **WHEN** both decode the train whistle of `xmas`
- **THEN** no sample differs by more than 2
