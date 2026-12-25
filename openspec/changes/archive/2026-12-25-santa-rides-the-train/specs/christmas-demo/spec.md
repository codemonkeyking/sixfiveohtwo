# Spec Delta

## ADDED Requirements

### Requirement: Santa rides the last train
For the last song the train MUST have, behind the locomotive and the tender, a mail car with the word `MAIL`, a passenger car with Santa at its window, a stock car with four reindeer whose first has a red nose, and the caboose, and no presents. The cars MUST change while no part of the train is on the page, and MUST stay to the end of the show. The change MUST come early enough that the whole of this train is on the page before the last song ends, whichever song that is, and no more than 10 seconds before the end of the song before it.

#### Scenario: The finale
- **WHEN** `xmas` plays its last song
- **THEN** the train with the mail car, the passenger car and the stock car, in that order, is on the page from the locomotive to the caboose before the song ends

#### Scenario: The change is not seen
- **WHEN** the cars change
- **THEN** the rows of the track on the page hold only snow
- **AND** Santa is not in the sky, and does not fly again

## MODIFIED Requirements

### Requirement: A train carries the presents
Until the last train, below the tree `xmas` MUST draw a train on a track, from left to right a steam locomotive with smoke above it, a tender, three flatcars and a red caboose. Every present MUST stand on a flatcar, every flatcar MUST carry at least one, and the presents MUST come in at least three colors.

#### Scenario: Loaded flatcars
- **WHEN** the whole train is on the page for the first time
- **THEN** three flatcar decks are below the tree, each with presents on it and none elsewhere
- **AND** the locomotive's red cab is left of the first deck and the caboose is right of the last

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

### Requirement: The show ends after the last song
`xmas` MUST play all twenty songs once, in a random order, and then end by itself when the curtain is down and the room is silent, with the shell prompt back. No shooting star may start during the last song, and no flight of Santa from 16 seconds before the end of the song before it.

#### Scenario: The whole show
- **WHEN** `xmas` runs with no key pressed
- **THEN** each of the twenty songs plays once
- **AND** the program ends with `VIDMOD` 0 and all voices off
