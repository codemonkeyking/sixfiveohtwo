# christmas-demo Specification

## Purpose

Two C example programs for the holidays: one plays Christmas songs in two-part harmony, the other plays them under a hires Christmas tree with blinking lights and a moving train that carries presents.

## Requirements

### Requirement: Carols plays a dozen songs once
`carols` MUST run from the OS shell as `/bin/carols.c`. It MUST play each of these twelve songs once, print each title on the text page as its song starts, and return after the last one with both voices off: Jingle Bells; O Tannenbaum; Deck the Halls; We Wish You a Merry Christmas; Silent Night; O Come, All Ye Faithful; Joy to the World; Hark! The Herald Angels Sing; The First Noel; God Rest Ye Merry, Gentlemen; Good King Wenceslas; Angels We Have Heard on High.

#### Scenario: Full program
- **WHEN** I enter the shell command `carols` and press no key
- **THEN** each of the twelve titles is shown once, in the order the songs play
- **AND** both voices end silent and the shell prompt returns

### Requirement: The songs play in a random order
Both programs MUST choose the order at random from the host's time when they start, so that runs at different times differ.

#### Scenario: Runs a second apart
- **WHEN** `carols` starts at 12 successive seconds
- **THEN** the 12 orders all differ

### Requirement: Songs are in two-part harmony
Every song MUST play its melody on voice 1 and a harmony part on voice 2. The two parts of a song MUST take the same number of ticks. Both voices MUST sound together, at different pitches, for at least half of each song.

#### Scenario: Harmony under the melody
- **WHEN** a song is recorded
- **THEN** both voices sound at different pitches for at least half of its length
- **AND** both parts end on the same tick

### Requirement: Notes are in tune and in time
Each note MUST sound within 1% of its equal-tempered pitch (A4 = 440 Hz) at 1,023,000 Hz. The time from the start of a note to the start of the next note or rest in its part MUST be a whole number of 1/60 s ticks, give or take 2 ms. Notes that start on the same tick in both parts MUST start within 2 ms of each other.

#### Scenario: Same tune in both programs
- **WHEN** `carols` and the first round of `xmas` are recorded, both started at the same time of day
- **THEN** both have the same pitches in the same order on each voice, and note lengths that differ by at most 4 ms

### Requirement: The tree scene
`xmas` MUST run from the OS shell as `/bin/xmas.c`. It MUST switch to the bitmap and draw on hires page 1 a green tree of at least three tiers centered on column 160, with a star on its top, a trunk and at least 12 lights. The whole scene MUST be drawn before its first frame is shown.

#### Scenario: First frame
- **WHEN** `xmas` reaches its first frame
- **THEN** `VIDMOD` is 1
- **AND** the star, tier, trunk and light colors are each on the page, the star above the tiers

### Requirement: A greeting stands above the star
`xmas` MUST write two centered lines in the hires font above the star: `Merry Christmas and Happy New Year,` and below it `Great Northern JJ`.

#### Scenario: Reading the greeting
- **WHEN** `xmas` reaches its first frame
- **THEN** both lines read correctly and end above the star

### Requirement: A train carries the presents
Below the tree `xmas` MUST draw a train on a track, from left to right a steam locomotive with smoke above it, a tender, three flatcars and a red caboose. Every present MUST stand on a flatcar, every flatcar MUST carry at least one, and the presents MUST come in at least three colors.

#### Scenario: Loaded flatcars
- **WHEN** `xmas` reaches its first frame
- **THEN** three flatcar decks are below the tree, each with presents on it and none elsewhere
- **AND** the locomotive's red cab is left of the first deck and the caboose is right of the last

### Requirement: The train drives round and round
The train MUST move left at about 30 columns a second, leave the page on the left, and come back on the right, again and again until a key is pressed. Its smoke MUST rise from the chimney, stay behind as the train drives on, and fade. Driving MUST leave the rest of the scene as it was.

#### Scenario: A minute of driving
- **WHEN** `xmas` runs for a minute after its first frame
- **THEN** the train has left the page and passed its first place again at least twice
- **AND** outside the rows of the train, no pixel has changed except where there is smoke or a shooting star

#### Scenario: Driving and music together
- **WHEN** the songs, the lights, the train and the smoke all run
- **THEN** no pass of the program takes longer than one and a half ticks

### Requirement: The lights blink
The lights MUST be in at least three color groups that turn bright and dim at different times, each group changing at least once a second. Blinking MUST NOT change the pixels of the tree.

#### Scenario: One second of blinking
- **WHEN** 60 frames pass after the first
- **THEN** every light group's displayed color has changed at least once
- **AND** at some frame one group is bright while another is dim
- **AND** outside the rows of the train, the smoke and the shooting stars, the page holds the same bytes as at the first frame

### Requirement: The music loops under the tree
`xmas` MUST play all twelve songs once a round, and start another round in a new random order after the last, until a key is pressed. A round MUST NOT open with the song that closed the one before.

#### Scenario: Second time round
- **WHEN** `xmas` runs past its twelfth song
- **THEN** all twelve play again in a different order
- **AND** no song plays twice in a row

### Requirement: A key ends either program
Any key MUST end either program within two ticks, also in the middle of a note. It MUST leave both voices off, the timer stopped, `KEYLAT` clear, `VIDMOD` 0 and text palette slots 0–15 as they were.

#### Scenario: Quit the tree
- **GIVEN** `xmas` is playing a note
- **WHEN** I press a key
- **THEN** both voices stop, `VIDMOD` is 0 and the shell prompt returns
- **AND** the key does not appear at the prompt

### Requirement: The train moves with one command a step
Each step of the train in `xmas` MUST move its picture with a single memory-manager command, whether the train is fully on the page or partly off either side. The picture MUST be the same as with a copy for each row.

#### Scenario: Count the commands
- **GIVEN** `xmas` is running with no smoke on the page
- **WHEN** the train moves one column
- **THEN** one command writes the rows of the train on page 1
- **AND** the page equals the one drawn row by row

### Requirement: A Christmas star shines
`xmas` MUST draw a Christmas star in the open sky beside the tree, apart from the star on the tree: long rays with a white middle, in a glow. The glow MUST swell and fade by palette while the middle stays white.

#### Scenario: Six seconds of shining
- **WHEN** 360 frames pass after the first
- **THEN** the glow has grown brighter and dimmer again, and was always brighter than the sky
- **AND** the middle has stayed white

### Requirement: Shooting stars cross the sky
Now and then a shooting star MUST cross the sky down and to the left, on either side of the tree, and burn out. It MUST pass only over sky and the small stars, and leave them as they were.

#### Scenario: A minute of sky
- **WHEN** `xmas` runs for a minute after its first frame
- **THEN** at least 8 shooting stars have crossed, some on each side of the tree
- **AND** none has covered the tree, the greeting or the Christmas star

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
