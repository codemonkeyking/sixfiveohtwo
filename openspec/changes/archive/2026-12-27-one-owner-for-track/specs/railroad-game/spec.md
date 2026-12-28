# Spec Delta

## MODIFIED Requirements

### Requirement: Track
A railroad MAY lay track between neighboring mileposts, from what it has, for up to 20 a turn: 1 for a milepost in the plain, 2 in hills, 4 in mountains and 3 for a city. No track goes over water. A piece of track MUST belong to one railroad. A railroad that has track at a city MUST NOT lay more there when that leaves fewer free pieces than there are railroads without one, and none MAY take the last free piece at the home of another that has none there. Pieces between two cities are not counted. For a place that a person points at, the game MUST show the cheapest way and its price, and lay it only after a yes, as far as the money goes.

#### Scenario: No is an answer
- **GIVEN** the way to a city and its price are shown
- **WHEN** the person presses `n`
- **THEN** no track is laid and no money is gone

#### Scenario: No piece has two owners
- **WHEN** four railroads lay track to all cities in turns
- **THEN** each piece has one owner, and each railroad can run to every city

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
