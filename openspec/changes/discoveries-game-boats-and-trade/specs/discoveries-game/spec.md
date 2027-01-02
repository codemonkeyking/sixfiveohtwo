# Spec Delta

## MODIFIED Requirements

### Requirement: Buildings
There MUST be eight buildings, each with one use: a granary keeps half of the food store when a city grows, walls double the defense, a library adds half to the knowledge, a mill adds half to the work, an aqueduct lets a city grow beyond 8, a market doubles the gold of the city without its trade, a harbor adds a food to each water sector that the city works, and a school adds half to the knowledge.

#### Scenario: A granary
- **GIVEN** a city with a granary
- **WHEN** it grows
- **THEN** half of the food that it needed is still in the store

#### Scenario: A harbor
- **GIVEN** a city that works two sectors of water
- **WHEN** its harbor is ready and it works the same sectors
- **THEN** it gains two food more in a turn

#### Scenario: A harbor inland
- **GIVEN** a city without water next to it
- **WHEN** I look at what it can build
- **THEN** a harbor is not in the list

### Requirement: Discoveries
There MUST be 20 discoveries in a tree from the first tools to the steam engine. A people MUST work on one whose needs it has, with the knowledge of all its cities. When the cost is reached, the people has it, and work left over counts for the next. Each MUST give a unit, a building, a wonder, work on the land, more from the land, or longer sight. The news of it MUST name all that it gives.

#### Scenario: A discovery is made
- **GIVEN** a people whose knowledge reaches the cost of pottery in this turn
- **WHEN** the turn ends
- **THEN** its cities can build granaries
- **AND** the person is told so with a sentence about pottery, and asked what comes next

#### Scenario: What sails are for
- **GIVEN** a people whose knowledge reaches the cost of sails in this turn
- **WHEN** the turn ends
- **THEN** the news names galleys, harbors, the wonder that needs sails, and the food that water gives

#### Scenario: Something is missing
- **GIVEN** a people without writing
- **WHEN** I look at what can be discovered
- **THEN** paper is not among it

### Requirement: Moving
A unit MUST move to any of its eight neighbors for the moves that the terrain costs, and may always take one step in a turn if it has not moved. The edge, water for all but boats and who boards one, and a second people in a sector MUST be refused with a reason, unless the step is an attack. A people MUST have at most 24 units.

#### Scenario: Into the hills
- **GIVEN** warriors with one move that have not moved, and hills that cost two
- **WHEN** they step into the hills
- **THEN** they are there, and have no moves left

#### Scenario: Into the water
- **GIVEN** warriors beside water without a boat
- **WHEN** they step into the water
- **THEN** a message says why they cannot, and they stay

### Requirement: Battles
A step onto a unit of another people or of barbarians MUST be a battle with the best defender there. Attack, defense, health, terrain, walls, kinds, support, experience and chance decide it, and the loser MUST be gone. The winner MUST keep the health that is left, and units that did not move in a turn MUST recover some. Settlers, traders and scouts cannot attack.

#### Scenario: Far stronger
- **GIVEN** 100 battles of healthy knights against warriors on grass
- **WHEN** all are fought
- **THEN** the knights win at least 90

#### Scenario: Better ground
- **GIVEN** 100 battles of swordsmen against spearmen on grass, and 100 against spearmen in hills
- **WHEN** all are fought
- **THEN** the swordsmen win fewer in the hills

### Requirement: The end
The game MUST end when the person has neither a city nor settlers, when no rival has either, when a people discovers the steam engine, or after turn 200, when points for citizens, discoveries and wonders decide. A page MUST say who won, how, and the points of all four.

#### Scenario: Steam
- **GIVEN** a rival needs one turn for the steam engine
- **WHEN** I end the turn
- **THEN** a page says that this rival has won with it, with the points of all four

#### Scenario: One rival is gone
- **GIVEN** the last city of one rival, which has no settlers, and two rivals with cities
- **WHEN** I destroy that city
- **THEN** a message says that this people is gone, and the game goes on

### Requirement: The tree is shown
The person MUST be able to look at all discoveries at any time: which are made, which are possible now, what each needs, and all that it gives.

#### Scenario: Looking ahead
- **WHEN** I open the tree and move to gunpowder
- **THEN** it says what gunpowder needs and what it gives

#### Scenario: Several gifts
- **WHEN** I open the tree and move to sails
- **THEN** it names galleys, harbors, the wonder that needs sails, and the food that water gives

## ADDED Requirements

### Requirement: Wonders
There MUST be six wonders, each built like a building, needing a discovery, and at most once in the world. Each MUST have one use for its whole people, which goes over with its city when that is taken. The list of what to build MUST say what a wonder does.

#### Scenario: Another was faster
- **GIVEN** my city builds a wonder that a rival finishes in this turn
- **WHEN** the turn ends
- **THEN** a message says who has it, my city builds nothing, and its work is kept

#### Scenario: A wonder changes hands
- **GIVEN** a rival's city of size 4 with a wonder and no unit
- **WHEN** my swordsmen enter it
- **THEN** the wonder works for my people

### Requirement: Gold
Each city MUST earn a gold in a turn for every two citizens, rounded up, and its people MUST keep it in one treasury. The panel MUST show the treasury, and the page of a city what the city earns.

#### Scenario: A turn
- **GIVEN** a people with 10 gold and one city of size 3, without a market, a route or a wonder
- **WHEN** the turn ends
- **THEN** it has 12 gold

### Requirement: Buying
In a city a person MUST be able to buy what is being built, for two gold for each work that is missing, and four for a wonder. It is then ready when the turn ends. Without enough gold it MUST be refused with the price.

#### Scenario: Walls in time
- **GIVEN** a city that lacks 15 work for its walls, and 40 gold
- **WHEN** I buy them and end the turn
- **THEN** the city has walls, and 30 gold were paid

### Requirement: Trade routes
Traders in another city of their people, at least six sectors from the one that built them, MUST be able to open a route, and are then gone. The city that built them earns a gold more in a turn, and one for each six sectors between the two. A city has one route of its own, and a new one replaces it. The route MUST end when either city is lost.

#### Scenario: A route
- **GIVEN** traders from a city of mine in another one 12 sectors away
- **WHEN** I press `R`
- **THEN** the traders are gone, and the city that built them earns 3 gold more in a turn

#### Scenario: Too near
- **GIVEN** traders in the city that built them
- **WHEN** I press `R`
- **THEN** a message says that the way is too short, and they stay

### Requirement: Boats
A city next to water MUST be able to build galleys with sails, and ships with the compass. Boats MUST move only on water and into cities of their people. A galley carries two units and a ship four. Only boats MUST be able to attack a boat on the water, and boats MUST NOT attack what is on land.

#### Scenario: Ashore
- **GIVEN** a galley beside grass
- **WHEN** I lead it onto the grass
- **THEN** a message says why it cannot go there, and it stays

### Requirement: Carrying units
A unit on land MUST board a boat of its people with room by stepping onto its sector, and then go wherever the boat goes. It lands by stepping onto land without another people's unit, which takes all its moves. Who is aboard MUST NOT attack, and is lost with the boat.

#### Scenario: To an island
- **GIVEN** settlers aboard a galley beside an island
- **WHEN** they step onto its grass and a turn later I press `B`
- **THEN** a city is there

#### Scenario: A full boat
- **GIVEN** a galley with two units aboard
- **WHEN** a third steps onto it
- **THEN** a message says that it is full, and the unit stays on land

#### Scenario: Sunk
- **GIVEN** a galley of mine with settlers aboard
- **WHEN** it loses a battle against a rival's ship
- **THEN** both are gone, and a message names them

### Requirement: Rivals at sea
A people of the machine with sails, settlers and no good land within their reach MUST bring them by boat to land where a city is possible, when there is any.

#### Scenario: A full mainland
- **GIVEN** a people of the machine with sails on an island without room for another city, and an empty island eight sectors away
- **WHEN** 60 turns have passed
- **THEN** it has a city on the other island
