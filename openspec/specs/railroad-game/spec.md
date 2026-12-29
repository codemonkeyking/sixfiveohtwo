# railroad-game Specification

## Purpose

`rails` is Lakes & Tidewater, a railroad game for one to four persons and computers, an example of a larger program in C.

## Requirements

### Requirement: Seats
`rails p c` MUST start a game with `p` persons and `c` computers, 1 to 4 together, and `rails` MUST ask for both. Anything else MUST print a usage line. Persons take turns at one keyboard.

#### Scenario: Only computers
- **WHEN** the operator enters `rails 0 4`
- **THEN** four computers play a game to its end without a key

### Requirement: Track
A railroad MAY lay track between neighboring mileposts, from what it has, for up to 20 a turn: 1 for a milepost in the plain, 2 in hills, 4 in mountains and 3 for a city. No track goes over water. A piece of track MUST belong to one railroad. For a place that a person points at, the game MUST show the cheapest way and its price, and lay it only after a yes, as far as the money goes.

#### Scenario: No is an answer
- **GIVEN** the way to a city and its price are shown
- **WHEN** the person presses `n`
- **THEN** no track is laid and no money is gone

#### Scenario: No piece has two owners
- **WHEN** four railroads lay track to all cities in turns
- **THEN** each piece has one owner, and each railroad can run to every city

### Requirement: A chosen start
A person MAY choose a milepost of the railroad's track as the start of new track. The way MUST then start there and be of new pieces only, also to a place that the railroad has, and the next one MUST start where the last one ended.

#### Scenario: A loop is closed
- **GIVEN** a railroad with track between two mileposts
- **WHEN** the person chooses one as the start and builds to the other
- **THEN** a second way of new pieces joins them

### Requirement: Engines and goods
An engine MUST run over track, up to the mileposts of its kind a turn. For each piece that belongs to another railroad it MUST pay 1 to that one, and a person MUST be asked before. In a city it MUST load goods that are made there and that a contract asks for, up to two loads, and deliver those that a contract wants there. The first engine of a kind that is bought MUST make engines two kinds before it old, and those go at half speed.

#### Scenario: The goods are where the engine is
- **GIVEN** a contract for goods that are made in the city where the engine stands
- **WHEN** it is told to run there
- **THEN** it loads them

#### Scenario: A fee
- **GIVEN** an engine whose way leads over nine pieces of a rival
- **WHEN** it runs there
- **THEN** its railroad has 9 less and the rival 9 more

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
The game MUST end after the round in which a railroad joins four of the seven big cities and is worth 250 or more in money, shares and half its engine, or after 60 turns. The one that is worth most MUST win. In a person's turn `q` MUST offer to leave, with or without saving. In a game of computers only, it MUST end the game.

#### Scenario: Computers finish
- **WHEN** four computers play at two different times
- **THEN** both games end, and they differ

### Requirement: Keys
What the panel says about keys MUST show those that can be used in a color that nothing else in the panel has. In the line of a person's turn, moving, building and choosing a start MUST have it only where they can be done.

#### Scenario: No track there
- **GIVEN** the cursor is on land that the railroad has no track to
- **WHEN** the panel is shown
- **THEN** the key to build has the color, and those to move and to choose a start do not

### Requirement: Where goods are made
In a person's turn the number of a contract MUST mark the cities on the map that make its goods, name them in the panel, and tell which contracts want them where and for how much. `g` MUST show the next kind of goods, and any other key MUST go back to the turn.

#### Scenario: Goods of a contract
- **GIVEN** the second contract is for beer
- **WHEN** the person presses `2`
- **THEN** Milwaukee and Cincinnati are marked and named

### Requirement: A chart of the shares
The page of the shares MUST show a chart with the price of each railroad at the start of every turn, as a line in its color that ends at a mark for the price of now. Leaving the page MUST show the map again.

#### Scenario: The price of now
- **GIVEN** a railroad has kept the money of a delivery in this turn
- **WHEN** a person opens the page of the shares
- **THEN** the line of that railroad ends one step lower

### Requirement: A saved game
A person MUST be able to save the game in the middle of a turn, and `rails` without arguments MUST then offer to go on with it: with the same map, money, contracts and rest of the turn. When the file cannot be written, the game MUST say so and go on. A file that is cut off or of something else MUST lead to a new game. The end of the game MUST remove its file.

#### Scenario: The next evening
- **GIVEN** a game that was saved in the second turn
- **WHEN** the person enters `rails` and presses `y`
- **THEN** the picture is as it was when the game was saved

### Requirement: Best results
After a game with persons, the four best results of persons so far MUST be shown and kept, with the worth, the railroad, the turn and the date.

#### Scenario: Better than the second
- **GIVEN** four results are kept
- **WHEN** a person ends with more than the second of them
- **THEN** the new one is second, and the last one is gone

### Requirement: Events
From the third turn on, about one round in eight MUST have an event, which all see marked or told, and which ends with the round. In a strike no engine is loaded or unloaded in one city. In a flood no engine runs to one city or to the mileposts around it. In snow each milepost in the mountains counts as two.

#### Scenario: A flood
- **GIVEN** a flood at Pittsburgh
- **WHEN** an engine runs there
- **THEN** it stops two mileposts before, and goes on in the next round

### Requirement: Computers look ahead
A computer MUST choose its contract by what it pays, the track and the time it takes, and also by what the best contract after it would be worth from where it ends.

#### Scenario: One on the way of the other
- **GIVEN** two contracts that are worth the same, and a third for goods of the city where the first one ends
- **WHEN** a computer chooses
- **THEN** it takes the first one

### Requirement: Cities stay open to every railroad
A railroad that has track at a city MUST NOT lay more there when that leaves fewer free pieces than there are railroads without one, and none MAY take the last free piece at the home of another that has none there. Pieces between two cities are not counted.

#### Scenario: The last places at a city
- **GIVEN** a city with two free pieces and two railroads without track there
- **WHEN** a railroad that has track there wants to lay another piece at it
- **THEN** the piece is not laid
