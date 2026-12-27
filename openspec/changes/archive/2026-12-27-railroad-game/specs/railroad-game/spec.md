# railroad-game Specification

## Purpose

`rails` is Lakes & Tidewater, a railroad game for one to four persons and computers, an example of a larger program in C.

## ADDED Requirements

### Requirement: Seats
`rails p c` MUST start a game with `p` persons and `c` computers, 1 to 4 together, and `rails` MUST ask for both. Anything else MUST print a usage line. Persons take turns at one keyboard.

#### Scenario: Only computers
- **WHEN** the operator enters `rails 0 4`
- **THEN** four computers play a game to its end without a key

### Requirement: Track
A railroad MAY lay track between neighboring mileposts, from what it has, for up to 20 a turn: 1 for a milepost in the plain, 2 in hills, 4 in mountains and 3 for a city. No track goes over water. A piece of track MUST belong to one railroad, but pieces that touch a city MAY be shared. For a place that a person points at, the game MUST show the cheapest way and its price, and lay it only after a yes, as far as the money goes.

#### Scenario: No is an answer
- **GIVEN** the way to a city and its price are shown
- **WHEN** the person presses `n`
- **THEN** no track is laid and no money is gone

### Requirement: Engines and goods
An engine MUST run over track of its own railroad only, up to the mileposts of its kind a turn. In a city it MUST load goods that are made there and that a contract asks for, up to two loads, and deliver those that a contract wants there. The first engine of a kind that is bought MUST make engines two kinds before it old, and those go at half speed.

#### Scenario: The goods are where the engine is
- **GIVEN** a contract for goods that are made in the city where the engine stands
- **WHEN** it is told to run there
- **THEN** it loads them

### Requirement: Contracts
Each railroad MUST have three contracts: goods, a city at least five mileposts from the nearest one that makes them, and a payment that grows with that distance. A new one MUST replace each that is met. A person MAY take three new ones, which ends the turn.

#### Scenario: Far pays more
- **WHEN** 200 contracts are dealt
- **THEN** each pays 8, one and a half for each milepost, and up to 7 more

### Requirement: Shares
For each delivery the owner MUST choose: all the money and a lower price of its shares, or a tenth for each of ten shares to those who hold them and a higher price. A railroad MAY buy one share a turn and sell any.

#### Scenario: Shared out
- **GIVEN** a railroad with 5 of its shares, a rival with 1, and 4 that nobody has
- **WHEN** it shares out 40
- **THEN** it gets 20 and the rival 4

### Requirement: The end
The game MUST end after the round in which a railroad joins four of the seven big cities and is worth 250 or more in money, shares and half its engine, or after 60 turns. The one that is worth most MUST win. `q` MUST end it early, after a yes.

#### Scenario: Computers finish
- **WHEN** four computers play at two different times
- **THEN** both games end, and they differ
