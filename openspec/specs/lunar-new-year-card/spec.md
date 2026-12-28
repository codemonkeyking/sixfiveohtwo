# lunar-new-year-card Specification

## Purpose

`lunar` is a card for the Lunar New Year of 2027, an example of an animation with music in C.

## Requirements

### Requirement: Doors open and close the show
`lunar` MUST show closed red doors with an upside-down character for fortune while it draws the square, slide them open, and close them after the last tune. Then it MUST return to the shell.

#### Scenario: The whole show
- **WHEN** nobody presses a key
- **THEN** the last picture is that of the closed doors, as at the start

### Requirement: The square
The card MUST show a goat in gold on a red disc, a couplet of four characters on each side, a greeting with the year, six lanterns that swing, fireworks that rise and burst, and a dragon on the poles of its dancers that crosses the page to the left and back to the right.

#### Scenario: The dragon passes
- **WHEN** the show has run for 400 passes
- **THEN** the dragon has been at the left and at the right edge of the page
- **AND** nothing it passed has changed

### Requirement: Five traditional tunes
The card MUST play Fengyang Flower Drum, Bai Xinnian, Mo Li Hua, Da Qi Luozi Ying Xinnian and Zizhu Diao, with a plucked voice and drums. Each note MUST be within 1% of its pitch and within a third of a tick, 6 ms, of its time, whatever is drawn. The melodies MUST be traditional, and `NOTICE` MUST name their sources.

#### Scenario: Note for note
- **WHEN** the show has played to its end
- **THEN** voice 1 has played the notes of the five tunes in turn, and no others

### Requirement: A key ends the card
Any key MUST end `lunar` within eight ticks, with all voices and the timer off, the key taken, and the text page back.

#### Scenario: At the doors
- **WHEN** a key is pressed while the doors open
- **THEN** the shell prompt returns

### Requirement: The tunes are in abc notation
`examples/lib/lunar/tunes.h` MUST be what `abc` makes of `examples/lib/lunar/tunes.abc`.

#### Scenario: The same file
- **WHEN** `abc lib/lunar/tunes.abc` runs in the shell
- **THEN** it prints `tunes.h`
