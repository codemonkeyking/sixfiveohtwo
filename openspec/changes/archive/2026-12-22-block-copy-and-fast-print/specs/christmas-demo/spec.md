# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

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
