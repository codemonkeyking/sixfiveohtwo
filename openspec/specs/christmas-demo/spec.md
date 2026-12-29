# christmas-demo Specification

## Purpose

Two C example programs for the holidays: one plays Christmas songs in two-part harmony, the other plays them under a hires Christmas tree with blinking lights and a moving train that carries presents.

## Requirements

### Requirement: Carols plays twenty songs once
`carols` MUST run from the OS shell as `/bin/carols.c`. It MUST play each of its twenty songs once, print each title on the text page as its song starts, and return after the last one with all voices off.

#### Scenario: Full program
- **WHEN** I enter the shell command `carols` and press no key
- **THEN** each of the twenty titles is shown once, in the order the songs play
- **AND** all voices end silent and the shell prompt returns

#### Scenario: The songs
- **WHEN** the titles are collected
- **THEN** they are Jingle Bells; O Tannenbaum; Deck the Halls; We Wish You a Merry Christmas; Silent Night; O Come, All Ye Faithful; Joy to the World; Hark! The Herald Angels Sing; The First Noel; God Rest Ye Merry, Gentlemen; Good King Wenceslas; Angels We Have Heard on High; Away in a Manger; What Child Is This?; We Three Kings; The Holly and the Ivy; Ding Dong Merrily on High; Good Christian Men, Rejoice; Jolly Old Saint Nicholas; and O Come, O Come, Emmanuel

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
- **WHEN** `carols` and `xmas` are recorded, both started at the same time of day
- **THEN** both have the same pitches in the same order on each voice, and note lengths that differ by at most 4 ms

### Requirement: The tree scene
`xmas` MUST run from the OS shell as `/bin/xmas.c`. It MUST switch to the bitmap and draw on hires page 1 a green tree of at least three tiers centered on column 160, with a star on its top, a trunk and at least 12 lights. The whole scene MUST be drawn behind the curtain before the show begins, with the locomotive and its tender at the right edge. The cars and the smoke come later.

#### Scenario: First frame
- **WHEN** the curtain of `xmas` is up
- **THEN** `VIDMOD` is 1
- **AND** the star, tier, trunk and light colors are each on the page, the star above the tiers
- **AND** the locomotive and the tender are on the track at the right edge, and no flatcar is

### Requirement: A greeting stands above the star
`xmas` MUST write two centered lines in the hires font above the star: `Merry Christmas and Happy New Year,` and below it `Great Northern JJ`.

#### Scenario: Reading the greeting
- **WHEN** the curtain of `xmas` is up
- **THEN** both lines read correctly and end above the star

### Requirement: A train carries the presents
Until the last train, below the tree `xmas` MUST draw a train on a track, from left to right a steam locomotive with smoke above it, a tender, three flatcars and a red caboose. Every present MUST stand on a flatcar, every flatcar MUST carry at least one, and the presents MUST come in at least three colors.

#### Scenario: Loaded flatcars
- **WHEN** the whole train is on the page for the first time
- **THEN** three flatcar decks are below the tree, each with presents on it and none elsewhere
- **AND** the locomotive's red cab is left of the first deck and the caboose is right of the last

### Requirement: The train drives round and round
Once it has gathered speed, the train MUST move left at about 30 columns a second, leave the page on the left, and come back on the right, again and again until a key is pressed. Its smoke MUST rise from the chimney, stay behind as the train drives on, and fade. Driving MUST leave the rest of the scene as it was.

#### Scenario: A minute of driving
- **WHEN** `xmas` runs for a minute after the train has reached its steady speed
- **THEN** the train has left the page and passed its first place again at least twice
- **AND** outside the rows of the train, no pixel has changed except where there is smoke, a star or Santa

#### Scenario: Driving and music together
- **WHEN** the songs, the lights, the train and the smoke all run
- **THEN** no pass of the program takes longer than one tick

### Requirement: The lights blink
The lights MUST be in at least three color groups that turn bright and dim at different times, each group changing at least once a second. Blinking MUST NOT change the pixels of the tree.

#### Scenario: One second of blinking
- **WHEN** 60 frames pass after the curtain is up
- **THEN** every light group's displayed color has changed at least once
- **AND** at some frame one group is bright while another is dim
- **AND** outside the rows of the train, the smoke, the stars and Santa, the page holds the same bytes as before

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
- **WHEN** 360 frames pass after the curtain is up
- **THEN** the glow has grown brighter and dimmer again, and was always brighter than the sky
- **AND** the middle has stayed white

### Requirement: Shooting stars cross the sky
Now and then a shooting star MUST cross the sky down and to the left, on either side of the tree, and burn out. It MUST pass only over sky and the small stars, and leave them as they were.

#### Scenario: A minute of sky
- **WHEN** `xmas` runs for a minute after the curtain is up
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

### Requirement: The tree is decorated
The tree in `xmas` MUST carry, beside its lights, a garland across each tier, silver tinsel, and at least 8 round ornaments in at least three colors. The decorations MUST lie on the tree and MUST NOT cover a light.

#### Scenario: Decorations
- **WHEN** the curtain of `xmas` is up
- **THEN** every tier has a garland that reaches both of its sides, and tinsel
- **AND** at least 8 ornaments in at least three colors are on the tree
- **AND** every light shows its whole bulb

### Requirement: The lights hang from a string
Each light MUST be a small bulb, longer than it is wide, that hangs from a light string on the tree. The bulbs MUST hang at five or more different angles, in no regular order.

#### Scenario: Bulbs
- **WHEN** the curtain of `xmas` is up
- **THEN** each of the lights is 8 to 14 pixels in size and longer than it is wide
- **AND** they point in at least five directions

### Requirement: The boughs have three greens
The boughs MUST show a light and a dark green beside the main one, in small uneven patches in every part of the tree.

#### Scenario: Looking at the tree
- **WHEN** the curtain of `xmas` is up
- **THEN** each of the two extra greens covers 10 to 40 percent of any 20 rows of boughs

### Requirement: Mountains stand beside the tree
`xmas` MUST draw two mountains with snow on top and rock below, behind the tree: on the left a wide one with a crater in its flat top, like Mt. St. Helens, and on the right a steep one with a sharp peak, like Mt. Hood.

#### Scenario: First frame
- **WHEN** the curtain of `xmas` is up
- **THEN** both mountains are on the page, one on each side of the tree, with their snow above their rock
- **AND** the left one is flat with a gap at the top and the right one ends in a point

### Requirement: The stars go round the pole
The stars in the sky MUST turn slowly to the left around the place of the pole star, 45.5 degrees above the ground as in Portland, Oregon, once in 30 to 45 minutes. They MUST pass behind everything else in the scene.

#### Scenario: Two minutes of night
- **WHEN** `xmas` runs for two minutes
- **THEN** the stars have turned by one angle around one point
- **AND** no star has shown in front of the tree, a mountain, the greeting or the Christmas star

### Requirement: The driver rods turn
The locomotive MUST have a rod that joins its three driving wheels and one that drives them. They MUST go round as the wheels roll, once in about 32 columns, and stand still when the train does.

#### Scenario: Driving
- **WHEN** the train moves 64 columns
- **THEN** the rods have gone round to the left twice, through at least 12 places
- **AND** nothing else in the picture of the train has changed

### Requirement: Steam follows the whistle
Steam MUST leave a whistle on the locomotive while the whistle is heard in the recording, starting and ending within 0.3 seconds of each blast, and at no other time. This MUST hold however many ticks the frames miss.

#### Scenario: A minute of recording
- **WHEN** the recording plays from start to end
- **THEN** there is steam at the whistle during each blast, the two short ones included
- **AND** there is none while only the engine or its bell is heard

#### Scenario: No recording
- **GIVEN** the recording is missing
- **WHEN** `xmas` runs
- **THEN** the whistle blows no steam

#### Scenario: Built inside the machine
- **GIVEN** `xmas` built with `cpp`, `mcc` and `asm`
- **WHEN** the recording plays from start to end
- **THEN** the steam starts and ends within 0.3 seconds of each blast, the last one included

### Requirement: Santa flies past the greeting
Santa's sleigh and four reindeer, with a red-nosed one in front, MUST fly across the page in front of the greeting, from the recording on until the last train. Each flight MUST come at a random time, at most 90 seconds after the one before, and from a random side. They MUST stay above the star on the tree, move their legs, and leave the greeting as it was.

#### Scenario: Five minutes
- **WHEN** `xmas` runs for five minutes
- **THEN** Santa has flown past at least three times, in 5 to 15 seconds each time, with pauses of different lengths
- **AND** nothing below row 21 was covered, and the greeting reads as before after each flight

#### Scenario: Several runs
- **WHEN** `xmas` starts at four different times of day
- **THEN** Santa's first flights start at different times
- **AND** he has flown both to the left and to the right, with Rudolph in front each time

### Requirement: A curtain opens and closes the show
`xmas` MUST show a closed red curtain with a gold fringe within a second, set the scene behind it, and then lift it to the top, before the train starts to move. After the last song it MUST come down again and hide the whole page. The scene and the train MUST show below its edge as it moves.

#### Scenario: Curtain up
- **WHEN** the show begins
- **THEN** the curtain rises from the bottom to the top, without going back, and is gone within 6 seconds

#### Scenario: Curtain down
- **WHEN** the last song is over
- **THEN** the curtain falls while the organ rings out, and hides the page 2 to 5 seconds after the last note
- **AND** it did not move during a song

### Requirement: The show ends after the last song
`xmas` MUST play all twenty songs once, or as many as `-n` asks for, in a random order, and then end by itself when the curtain is down and the room is silent, with the shell prompt back. No shooting star may start during the last song, and no flight of Santa from 16 seconds before the end of the song before it.

#### Scenario: The whole show
- **WHEN** `xmas` runs with no key pressed
- **THEN** each of the twenty songs plays once
- **AND** the program ends with `VIDMOD` 0 and all voices off

### Requirement: The decorations glitter
The garlands, the tinsel and the star on the tree MUST change brightness at least once a second. This MUST NOT change the pixels of the tree.

#### Scenario: One second of glitter
- **WHEN** 60 frames pass after the curtain is up
- **THEN** a displayed color of the garland, of the tinsel and of the tree's star has changed
- **AND** the pixels of the tree are the same, except where there is smoke

### Requirement: A recording opens the scene
`xmas` MUST show the finished scene and then play its one-minute recording of a steam train and its whistle once, to the end. The first song MUST start only when the recording is over, within a second of its end. The recording MUST NOT play again.

#### Scenario: Opening
- **GIVEN** the recording is in place
- **WHEN** `xmas` starts its show
- **THEN** the recording plays with no music beside it
- **AND** the first song starts within a second of its end

#### Scenario: No recording
- **GIVEN** the recording is missing
- **WHEN** `xmas` runs
- **THEN** the first song starts when the curtain is up, within 6 seconds of the start of the show
- **AND** the train pulls in as it does with the recording

#### Scenario: Key during the recording
- **WHEN** I press a key while the recording plays
- **THEN** it stops and the shell prompt returns within two ticks

### Requirement: The train pulls in slowly
On its first pass the train MUST start from a stop as the recording starts, at the right edge with the locomotive and the tender on the page and the cars out of sight, and its speed MUST keep rising until it reaches the steady speed, before the train is out of sight. The locomotive MUST reach the left edge of the page one minute after the start, give or take a second. The train MUST NOT slow down or jump, and MUST keep the steady speed from then on.

#### Scenario: Pulling in
- **WHEN** a minute has passed since the show began
- **THEN** the front of the locomotive is within 10 columns of the left edge
- **AND** the train covered more columns in each 10 seconds than in the 10 before, and gained more speed in the second half minute than in the first
- **AND** no step was longer than one column

#### Scenario: Second pass
- **WHEN** the train comes back on the right
- **THEN** it moves at the steady speed of about 30 columns a second from its first column

### Requirement: Smoke turns gray as it drifts
Each puff of smoke MUST leave the chimney nearly white and grow and darken through at least five shades of gray as it rises, until it is gone. Several puffs MUST be visible at once while the chimney is on the page, and those at different heights MUST be able to differ in shade.

#### Scenario: A trail of smoke
- **WHEN** the train drives at its steady speed across the middle of the page
- **THEN** at least three puffs are on the page, each darker than the younger one below it
- **AND** each shade shown is a gray

#### Scenario: Smoke at the edge
- **WHEN** the chimney crosses the left or right edge
- **THEN** puffs are cut off at the edge, and none appears on the opposite side

### Requirement: The songs are read from a file
`carols` and `xmas` MUST read each song from `/lib/carols/songs` when it is about to play, and hold one at a time. That file MUST be what `asm` makes of `/lib/carols/songs.asm`.

#### Scenario: The file matches its source
- **WHEN** `asm lib/carols/songs.asm` runs in the shell
- **THEN** `lib/carols/songs` is unchanged

#### Scenario: No song file
- **GIVEN** a root without `/lib/carols/songs`
- **WHEN** `carols` runs
- **THEN** it prints `carols: cannot read the songs` and returns
- **AND** `xmas` shows its scene in silence and ends by itself

### Requirement: xmas pages its opening and its curtain
`xmas` MUST keep the code that sets its scene and moves its curtain in segments of its image, and the code of its frame loop in main memory.

#### Scenario: The whole show
- **WHEN** `xmas` runs to its end
- **THEN** its notes are those of its songs, the curtain is down at the end, and no file is left open

### Requirement: The scene is loaded from a file
`xmas` MUST read its finished scene from `/lib/xmas/scene`, and MUST be ready to lift the curtain within 2.5 seconds. That file MUST be what `/lib/xmas/scene.c` writes.

#### Scenario: A quick start
- **WHEN** `xmas` starts
- **THEN** the closed curtain shows within half a second and the scene behind it is ready within 2.5 seconds

#### Scenario: The scene is drawn again
- **WHEN** `./lib/xmas/scene.c` runs in the shell
- **THEN** it prints `scene: done` and `lib/xmas/scene` is unchanged

#### Scenario: No scene file
- **GIVEN** a root whose `/lib/xmas/scene` is missing or too short
- **WHEN** `xmas` runs
- **THEN** it prints `xmas: cannot read the scene` on the text page and returns

### Requirement: Santa rides the last train
For the last song the train MUST have, behind the locomotive and the tender, a mail car with the word `MAIL`, a passenger car with Santa at its window, a stock car with four reindeer whose first has a red nose, and the caboose, and no presents. The cars MUST change while no part of the train is on the page, and MUST stay to the end of the show.

#### Scenario: The finale
- **WHEN** `xmas` plays its last song
- **THEN** the train with the mail car, the passenger car and the stock car, in that order, is on the page from the locomotive to the caboose before the song ends

#### Scenario: The change is not seen
- **WHEN** the cars change
- **THEN** the rows of the track on the page hold only snow
- **AND** Santa is not in the sky, and does not fly again

### Requirement: The number of songs can be chosen
`xmas -n songs` MUST play that many different songs, from 1 to 20, chosen at random. Any other argument MUST print `usage: xmas [-n songs], 1 to 20` and show nothing.

#### Scenario: Three songs
- **WHEN** the operator enters `xmas -n 3`
- **THEN** three different songs play, and Santa's train comes before the curtain closes

#### Scenario: A wrong number
- **WHEN** the operator enters `xmas -n 21`
- **THEN** the usage is printed and the prompt returns

### Requirement: One song has both trains
With `-n 1` the train with the presents MUST drive off the page, and Santa's train MUST come next and drive all the way across. The curtain MUST close only when the song is over and Santa's train has left the page, and no train MUST be seen under it. The song MUST NOT be repeated or cut.

#### Scenario: The song is over first
- **GIVEN** `xmas -n 1` with a song shorter than the round of Santa's train
- **WHEN** the song ends
- **THEN** Santa's train drives on until it has left the page
- **AND** then the curtain closes

### Requirement: cc builds xmas
`cc xmas.c` MUST build `xmas` with `cpp`, `mcc` and `asm`. It MUST show the recorded page on every frame of its first 1,500, in at most 1,530 ticks.

#### Scenario: The frames are known
- **GIVEN** `xmas` started at the time of day that a test sets
- **WHEN** it has shown 1,500 frames
- **THEN** every frame was the recorded one, and at most 1,530 ticks have passed

### Requirement: Slow passes do not slow the music
When a pass of `xmas` takes more than a tick, the music MUST play the ticks it missed in the next one, so that every note starts within three ticks of its time in the song.

#### Scenario: A whole show
- **WHEN** all twenty songs have played, while the train, the sky and Santa move
- **THEN** no note started more than three ticks early or late

### Requirement: Few ticks are lost to the picture
During the songs `xmas` MUST finish 7,200 passes in no more than 7,202 ticks, Santa's flights included.

#### Scenario: A minute of a song
- **WHEN** `xmas` has shown 7,200 frames and shows 7,200 more
- **THEN** they take at most 7,202 ticks

### Requirement: The last train comes in time
The change to the last train MUST come early enough that the whole of this train is on the page before the last song ends, whichever song that is, and no more than 10 seconds before the end of the song before it.

#### Scenario: Not before its time
- **WHEN** the song before the last has more than 10 seconds to go
- **THEN** the train still has the cars it had before
