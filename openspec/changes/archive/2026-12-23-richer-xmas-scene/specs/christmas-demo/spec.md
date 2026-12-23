# Spec Delta

## ADDED Requirements

### Requirement: The tree is decorated
The tree in `xmas` MUST carry, beside its lights, a garland across each tier, silver tinsel, and at least 8 round ornaments in at least three colors. The decorations MUST lie on the tree and MUST NOT cover a light.

#### Scenario: Decorations at the first frame
- **WHEN** the curtain of `xmas` is up
- **THEN** every tier has a garland that reaches both of its sides, and tinsel
- **AND** at least 8 ornaments in at least three colors are on the tree
- **AND** every light shows its whole bulb

### Requirement: The lights hang from a string
Each light MUST be a small bulb, longer than it is wide, that hangs from a light string on the tree. The bulbs MUST hang at five or more different angles, in no regular order.

#### Scenario: Bulbs at the first frame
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
Steam MUST leave a whistle on the locomotive while the whistle is heard in the recording, starting and ending within 0.3 seconds of each blast, and at no other time.

#### Scenario: A minute of recording
- **WHEN** the recording plays from start to end
- **THEN** there is steam at the whistle during each blast, the two short ones included
- **AND** there is none while only the engine or its bell is heard

#### Scenario: No recording
- **GIVEN** the recording is missing
- **WHEN** `xmas` runs
- **THEN** the whistle blows no steam

### Requirement: Santa flies past the greeting
Santa's sleigh and four reindeer, with a red-nosed one in front, MUST fly across the page in front of the greeting, all through the scene, the recording included. Each flight MUST come at a random time, at most 90 seconds after the one before, and from a random side. They MUST stay above the star on the tree, move their legs, and leave the greeting as it was.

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
`xmas` MUST play all twenty songs once, in a random order, and then end by itself when the curtain is down and the room is silent, with the shell prompt back. No shooting star and no flight of Santa may start during the last song.

#### Scenario: The whole show
- **WHEN** `xmas` runs with no key pressed
- **THEN** each of the twenty songs plays once
- **AND** the program ends with `VIDMOD` 0 and all voices off

### Requirement: The decorations glitter
The garlands, the tinsel and the star on the tree MUST change brightness at least once a second. This MUST NOT change the pixels of the tree.

#### Scenario: One second of glitter
- **WHEN** 60 frames pass after the first
- **THEN** a displayed color of the garland, of the tinsel and of the tree's star has changed
- **AND** the pixels of the tree are the same, except where there is smoke

### Requirement: A recording opens the scene
`xmas` MUST show the finished scene and then play its one-minute recording of a steam train and its whistle once, to the end. The first song MUST start only when the recording is over, within a second of its end. The recording MUST NOT play again.

#### Scenario: Opening
- **GIVEN** the recording is in place
- **WHEN** `xmas` runs from its first frame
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
- **WHEN** a minute has passed since the first frame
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

## RENAMED Requirements

- FROM: `### Requirement: Carols plays a dozen songs once`
- TO: `### Requirement: Carols plays twenty songs once`

## REMOVED Requirements

### Requirement: The music loops under the tree
**Reason**: The show has an end now, with a curtain.
**Migration**: Start `xmas` again for another show in a new order.

## MODIFIED Requirements

### Requirement: Carols plays twenty songs once
`carols` MUST run from the OS shell as `/bin/carols.c`. It MUST play each of its twenty songs once, print each title on the text page as its song starts, and return after the last one with all voices off.

#### Scenario: Full program
- **WHEN** I enter the shell command `carols` and press no key
- **THEN** each of the twenty titles is shown once, in the order the songs play
- **AND** all voices end silent and the shell prompt returns

#### Scenario: The songs
- **WHEN** the titles are collected
- **THEN** they are Jingle Bells; O Tannenbaum; Deck the Halls; We Wish You a Merry Christmas; Silent Night; O Come, All Ye Faithful; Joy to the World; Hark! The Herald Angels Sing; The First Noel; God Rest Ye Merry, Gentlemen; Good King Wenceslas; Angels We Have Heard on High; Away in a Manger; What Child Is This?; We Three Kings; The Holly and the Ivy; Ding Dong Merrily on High; Good Christian Men, Rejoice; Jolly Old Saint Nicholas; and O Come, O Come, Emmanuel

### Requirement: The tree scene
`xmas` MUST run from the OS shell as `/bin/xmas.c`. It MUST switch to the bitmap and draw on hires page 1 a green tree of at least three tiers centered on column 160, with a star on its top, a trunk and at least 12 lights. The whole scene MUST be drawn behind the curtain before the show begins, with the locomotive and its tender at the right edge. The cars and the smoke come later.

#### Scenario: First frame
- **WHEN** the curtain of `xmas` is up
- **THEN** `VIDMOD` is 1
- **AND** the star, tier, trunk and light colors are each on the page, the star above the tiers
- **AND** the locomotive and the tender are on the track at the right edge, and no flatcar is

### Requirement: A train carries the presents
Below the tree `xmas` MUST draw a train on a track, from left to right a steam locomotive with smoke above it, a tender, three flatcars and a red caboose. Every present MUST stand on a flatcar, every flatcar MUST carry at least one, and the presents MUST come in at least three colors.

#### Scenario: Loaded flatcars
- **WHEN** the whole train is on the page for the first time
- **THEN** three flatcar decks are below the tree, each with presents on it and none elsewhere
- **AND** the locomotive's red cab is left of the first deck and the caboose is right of the last

### Requirement: The train drives round and round
Once it has gathered speed, the train MUST move left at about 30 columns a second, leave the page on the left, and come back on the right, again and again until a key is pressed. Its smoke MUST rise from the chimney, stay behind as the train drives on, and fade. Driving MUST leave the rest of the scene as it was.

#### Scenario: A minute of driving
- **WHEN** `xmas` runs for a minute after the train has reached its steady speed
- **THEN** the train has left the page and passed its first place again at least twice
- **AND** outside the rows of the train, no pixel has changed except where there is smoke or a shooting star

#### Scenario: Driving and music together
- **WHEN** the songs, the lights, the train and the smoke all run
- **THEN** no pass of the program takes longer than one tick
