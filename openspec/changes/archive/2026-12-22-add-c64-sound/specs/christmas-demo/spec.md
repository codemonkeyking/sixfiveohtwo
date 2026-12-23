# Spec Delta

## ADDED Requirements

### Requirement: Notes fade instead of stopping
In both programs each voice MUST start a note with an envelope attack and end it with a release, with no silence between two notes that follow each other in a part. A repeated note MUST be heard as a new note. The last note of a song MUST let go before the next song starts, and its room MUST ring out, to 60 dB below a voice's full level, before the program returns.

#### Scenario: Repeated notes
- **WHEN** "Jingle Bells" plays its first three notes, which have one pitch
- **THEN** each starts a new attack
- **AND** the sound between them never falls silent

#### Scenario: End of the last song
- **WHEN** `carols` plays its last song to the end
- **THEN** the recording fades to silence before the shell prompt returns

### Requirement: A pedal bass carries the songs
Every song MUST have a bass part on voice 3 that lasts as long as the melody, sounds below both other parts, and never falls outside 65 to 160 Hz. Each bass note MUST be in consonance with the harmony for at least three quarters of the time that both sound.

#### Scenario: Bass under a song
- **WHEN** a song is recorded
- **THEN** voice 3 sounds for at least three quarters of its length, below voices 1 and 2
- **AND** all three parts end on the same tick

### Requirement: The organ stands in a cathedral
Both programs MUST play in a room that rings for at least three seconds. The bass MUST be the strongest part below 160 Hz, and the whole MUST NOT clip.

#### Scenario: After a song
- **WHEN** a song's last chord has let go
- **THEN** the room is still heard a second later

### Requirement: The songs sound like a pipe organ
A held note MUST keep its level until it is released or repeated. When a part repeats a pitch, the first note MUST let go no more than 3 ticks early, so that the second is heard. The last notes of a song MUST take at least one second to fade.

#### Scenario: Held chord
- **WHEN** a melody note lasts longer than half a second
- **THEN** its level at the end is within a fifth of its level a quarter of a second after it starts

## MODIFIED Requirements

### Requirement: Notes are in tune and in time
Each note MUST sound within 1% of its equal-tempered pitch (A4 = 440 Hz) at 1,023,000 Hz. The time from the start of a note to the start of the next note or rest in its part MUST be a whole number of 1/60 s ticks, give or take 2 ms. Notes that start on the same tick in both parts MUST start within 2 ms of each other.

#### Scenario: Same tune in both programs
- **WHEN** `carols` and the first round of `xmas` are recorded, both started at the same time of day
- **THEN** both have the same pitches in the same order on each voice, and note lengths that differ by at most 4 ms
