# Spec Delta

## MODIFIED Requirements

### Requirement: Santa rides the last train
For the last song the train MUST have, behind the locomotive and the tender, a mail car with the word `MAIL`, a passenger car with Santa at its window, a stock car with four reindeer whose first has a red nose, and the caboose, and no presents. The cars MUST change while no part of the train is on the page, and MUST stay to the end of the show.

#### Scenario: The finale
- **WHEN** `xmas` plays its last song
- **THEN** the train with the mail car, the passenger car and the stock car, in that order, is on the page from the locomotive to the caboose before the song ends

#### Scenario: The change is not seen
- **WHEN** the cars change
- **THEN** the rows of the track on the page hold only snow
- **AND** Santa is not in the sky, and does not fly again

## ADDED Requirements

### Requirement: The last train comes in time
The change to the last train MUST come early enough that the whole of this train is on the page before the last song ends, whichever song that is, and no more than 10 seconds before the end of the song before it.

#### Scenario: Not before its time
- **WHEN** the song before the last has more than 10 seconds to go
- **THEN** the train still has the cars it had before
