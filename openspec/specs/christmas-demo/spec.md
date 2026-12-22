# christmas-demo Specification

## Purpose

Two C example programs for the holidays: one plays Christmas songs in two-part harmony, the other plays them under a hires Christmas tree with blinking lights and presents.

## Requirements

### Requirement: Carols plays five songs once
`carols` MUST run from the OS shell as `/bin/carols.c`. It MUST play Jingle Bells, O Christmas Tree, Deck the Halls, We Wish You a Merry Christmas and Silent Night, in that order, print each title on the text page as its song starts, and return after the last one with both voices off.

#### Scenario: Full program
- **WHEN** I enter the shell command `carols` and press no key
- **THEN** the five titles are on the text page in order
- **AND** both voices end silent and the shell prompt returns

#### Scenario: Jingle Bells opens the program
- **WHEN** the sound of `carols` is recorded
- **THEN** the first three melody notes have the same pitch, the third lasts twice as long as the first, and silence separates them

### Requirement: Songs are in two-part harmony
Every song MUST play its melody on voice 1 and a harmony part on voice 2. The two parts of a song MUST take the same number of ticks. Both voices MUST sound together, at different pitches, for at least half of each song.

#### Scenario: Harmony under the melody
- **WHEN** a song is recorded
- **THEN** both voices sound at different pitches for at least half of its length
- **AND** both parts end on the same tick

### Requirement: Notes are in tune and in time
Each note MUST sound within 1% of its equal-tempered pitch (A4 = 440 Hz) at 1,023,000 Hz. Each note with the silence after it MUST take a whole number of 1/60 s ticks, give or take 2 ms. Notes that start on the same tick in both parts MUST start within 2 ms of each other.

#### Scenario: Same tune in both programs
- **WHEN** the first song is recorded from `carols` and from `xmas`
- **THEN** both have the same pitches in the same order on each voice, and note lengths that differ by at most 4 ms

### Requirement: The tree scene
`xmas` MUST run from the OS shell as `/bin/xmas.c`. It MUST switch to the bitmap and draw on hires page 1 a green tree of at least three tiers centered on column 160, a star on its top, a trunk, at least 12 lights on the tree, and at least three wrapped presents of different colors below the lowest tier. The whole scene MUST be drawn before its first frame is shown.

#### Scenario: First frame
- **WHEN** `xmas` reaches its first frame
- **THEN** `VIDMOD` is 1
- **AND** the star, tier, trunk, light and present colors are each on the page, the star above the tiers and the presents below them

### Requirement: The lights blink
The lights MUST be in at least three color groups that turn bright and dim at different times, each group changing at least once a second. Blinking MUST NOT change the pixels of the page.

#### Scenario: One second of blinking
- **WHEN** 60 frames pass after the first
- **THEN** every light group's displayed color has changed at least once
- **AND** at some frame one group is bright while another is dim
- **AND** the hires page holds the same bytes as at the first frame

### Requirement: The music loops under the tree
`xmas` MUST play the five songs in the order `carols` does and start again at the first after the last, until a key is pressed.

#### Scenario: Second time round
- **WHEN** `xmas` runs past the end of Silent Night
- **THEN** Jingle Bells starts again

### Requirement: A key ends either program
Any key MUST end either program within two ticks, also in the middle of a note. It MUST leave both voices off, the timer stopped, `KEYLAT` clear, `VIDMOD` 0 and text palette slots 0–15 as they were.

#### Scenario: Quit the tree
- **GIVEN** `xmas` is playing a note
- **WHEN** I press a key
- **THEN** both voices stop, `VIDMOD` is 0 and the shell prompt returns
- **AND** the key does not appear at the prompt
