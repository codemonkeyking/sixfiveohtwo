# lunar-new-year-card Specification

## Purpose

`lunar` is a card for the Lunar New Year with the animal of its year, an example of an animation with music in C.

## Requirements

### Requirement: Doors open and close the show
`lunar` MUST show closed red doors with an upside-down character for fortune while it draws the square, slide them open, and close them after the last tune. Then it MUST return to the shell.

#### Scenario: The whole show
- **WHEN** nobody presses a key
- **THEN** the last picture is that of the closed doors, as at the start

### Requirement: The square
The card MUST show the animal of its year in gold on a red disc, a couplet of four characters on each side, a greeting with the year, its animal and the first and last day of the festival, six lanterns that swing, fireworks that rise and burst, and a dragon on the poles of its dancers that crosses the page to the left and back to the right.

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

### Requirement: The clock chooses the year
Without an argument, `lunar` MUST show the card of the latest new year whose festival, 15 days from the new year's day on, has begun and is not over, and otherwise that of the next new year.

#### Scenario: Before the new year
- **WHEN** `lunar` starts on 2026-12-24
- **THEN** the card is for 2027, the goat

#### Scenario: The last day of the festival
- **WHEN** `lunar` starts on 2027-02-20
- **THEN** the card is for 2027, the goat

#### Scenario: After the festival
- **WHEN** `lunar` starts on 2027-02-21
- **THEN** the card is for 2028, the monkey

#### Scenario: A festival that ends on a leap day
- **WHEN** `lunar` starts on 2056-02-29 and on 2056-03-01
- **THEN** the cards are for 2056, the rat, and for 2057, the ox

### Requirement: The dates come from a table
`lunar` MUST know the date of the new year for each year from 2026 to 2060, as in the Chinese calendar at UTC+8.

#### Scenario: Early and late dates
- **WHEN** the cards of 2027, 2034 and 2042 are shown
- **THEN** their dates are February 6, February 19 and January 22

### Requirement: The greeting has the days of the festival
The greeting MUST show the first and the last of the 15 days of the festival, with the second month only when it is another one, clear of the string of the lanterns.

#### Scenario: Within a month
- **WHEN** the card of 2027 is shown
- **THEN** its greeting has "Feb 6 - 20"

#### Scenario: Into another month
- **WHEN** the cards of 2028 and 2053 are shown
- **THEN** their greetings have "Jan 26 - Feb 9" and "Feb 19 - Mar 5"

### Requirement: An argument chooses the year
`lunar` with a year MUST show the card of that year, whatever the clock says.

#### Scenario: Another year
- **WHEN** `lunar 2030` runs on 2026-12-24
- **THEN** the card is for 2030, the dog

### Requirement: An unknown year is an error
When the year is not in the table, or the arguments are not one year, `lunar` MUST print a message with the offending value and return status 1, with the text page still shown and no sound.

#### Scenario: An argument outside the table
- **WHEN** `lunar 2061` runs
- **THEN** it prints a message that has `2061` and the years it knows
- **AND** the status is 1

#### Scenario: The clock is past the table
- **WHEN** `lunar` starts on 2060-12-24
- **THEN** it prints a message that has `2061` and the years it knows

### Requirement: Each year has its animal
The card MUST show the animal of its year: rat, ox, tiger, rabbit, dragon, snake, horse, goat, monkey, rooster, dog or pig, from 2032 on in this order and again every 12 years. No two animals may have the same picture or the same character in the couplet.

#### Scenario: Twelve years
- **WHEN** the cards of 2026 to 2037 are shown
- **THEN** the greetings name the horse, goat, monkey, rooster, dog, pig, rat, ox, tiger, rabbit, dragon and snake
- **AND** the twelve pictures on the red disc differ, and so do the twelve first characters of the left couplet
