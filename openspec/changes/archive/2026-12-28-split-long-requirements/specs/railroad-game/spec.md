# Spec Delta

## MODIFIED Requirements

### Requirement: Track
A railroad MAY lay track between neighboring mileposts, from what it has, for up to 20 a turn: 1 for a milepost in the plain, 2 in hills, 4 in mountains and 3 for a city. No track goes over water. A piece of track MUST belong to one railroad. For a place that a person points at, the game MUST show the cheapest way and its price, and lay it only after a yes, as far as the money goes.

#### Scenario: No is an answer
- **GIVEN** the way to a city and its price are shown
- **WHEN** the person presses `n`
- **THEN** no track is laid and no money is gone

#### Scenario: No piece has two owners
- **WHEN** four railroads lay track to all cities in turns
- **THEN** each piece has one owner, and each railroad can run to every city

## ADDED Requirements

### Requirement: Cities stay open to every railroad
A railroad that has track at a city MUST NOT lay more there when that leaves fewer free pieces than there are railroads without one, and none MAY take the last free piece at the home of another that has none there. Pieces between two cities are not counted.

#### Scenario: The last places at a city
- **GIVEN** a city with two free pieces and two railroads without track there
- **WHEN** a railroad that has track there wants to lay another piece at it
- **THEN** the piece is not laid
