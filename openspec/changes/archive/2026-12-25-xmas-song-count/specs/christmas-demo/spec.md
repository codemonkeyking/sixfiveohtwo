# Spec Delta

## ADDED Requirements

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

## MODIFIED Requirements

### Requirement: The show ends after the last song
`xmas` MUST play all twenty songs once, or as many as `-n` asks for, in a random order, and then end by itself when the curtain is down and the room is silent, with the shell prompt back. No shooting star may start during the last song, and no flight of Santa from 16 seconds before the end of the song before it.

#### Scenario: The whole show
- **WHEN** `xmas` runs with no key pressed
- **THEN** each of the twenty songs plays once
- **AND** the program ends with `VIDMOD` 0 and all voices off
