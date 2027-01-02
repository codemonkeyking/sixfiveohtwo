# discoveries-game Specification

## Purpose

A game of cities and discoveries for one person, an example in C with pictures on the hires page: a people settles an unknown land, learns, and competes with three peoples that the machine leads by the same rules.

## Requirements

### Requirement: Start
`ages` MUST begin a new game when no game is saved: the map is shown around the person's settlers, in turn 1. Any argument MUST print how to use the program and end with status 1.

#### Scenario: A new game
- **GIVEN** no saved game
- **WHEN** I enter the shell command `ages`
- **THEN** the hires page shows my settlers with the cursor on them, and turn 1

#### Scenario: A wrong argument
- **WHEN** I enter the shell command `ages -x`
- **THEN** a line with `-x` and the usage is printed
- **AND** the status is 1

### Requirement: The map
Each new game MUST have another map of 64×40 sectors of water, grass, plain, desert, forest, hills and mountains, with water at its edges. Each of the four peoples MUST begin with settlers, warriors and scouts. Their places MUST be joined by land and at least 16 sectors apart, counted as the larger of the distances in columns and rows.

#### Scenario: Many maps
- **WHEN** 20 maps are made from different seeds
- **THEN** in each the four places are joined by land and each two of them at least 16 sectors apart
- **AND** a city at any of the places can feed three citizens

### Requirement: What a person sees
A sector MUST be black until it has been within two sectors of a unit or city of the person. After that its terrain, and a city as last seen, MUST stay on the map. Units of rivals and barbarians MUST be shown only while they are within two sectors of a unit or city of the person.

#### Scenario: A unit goes ahead
- **WHEN** a unit of mine moves a sector into black land
- **THEN** the sectors within two of it are shown

#### Scenario: A rival leaves
- **GIVEN** a unit of a rival two sectors from my city
- **WHEN** it moves out of sight
- **THEN** the map no longer shows it

### Requirement: Pictures
The map MUST show 20×10 sectors, each as a picture of 16×16 pixels. Every terrain, fields, mines, every kind of unit and a city MUST have a picture of its own. Units and cities of the four peoples and of the barbarians MUST differ in color and in the pattern of a mark, so that they can be told apart without colors. A city MUST show its size.

#### Scenario: Two units of a kind
- **GIVEN** archers of each people and of the barbarians side by side
- **WHEN** the map is shown
- **THEN** all have the same figure, and no two have the same mark in shades of gray

#### Scenario: Fields
- **GIVEN** a sector of grass with fields beside one without
- **WHEN** the map is shown
- **THEN** their pictures differ

### Requirement: Quick keys
A key that moves the cursor or a unit without a battle MUST be answered on the screen within a tenth of a second at 1.023 MHz, also when the map scrolls.

#### Scenario: At the edge of the picture
- **WHEN** a cursor key makes the map scroll
- **THEN** the new picture is complete within 102,300 cycles

### Requirement: Founding a city
Settlers MUST be able to found a city of size 1 on land with a name of its own, and are then gone. A city closer than three sectors to another, on mountains or on water, or a thirteenth of a people, MUST be refused with a reason, and nothing changes.

#### Scenario: The first city
- **GIVEN** settlers on grass
- **WHEN** I press `B`
- **THEN** a city of size 1 with a name is there, and the settlers are gone

#### Scenario: Too close
- **GIVEN** settlers two sectors from a city
- **WHEN** I press `B`
- **THEN** a message says that a city is too close, and the settlers stay

### Requirement: Land of a city
A city MUST work its own sector and one more for each citizen, among the 20 that are within two columns and rows without the corners. No sector may be worked by two cities, or by one while a rival's unit is on it. Terrain, discoveries and buildings decide how much food, work and knowledge a sector gives.

#### Scenario: Two cities side by side
- **GIVEN** two cities three sectors apart
- **WHEN** both choose their land
- **THEN** no sector is worked by both

### Requirement: Aim of a city
A city MUST choose the sectors that are best for its aim: balance, food, work or knowledge. The person MUST be able to change the aim, and the panel MUST show at once what the city then gains in a turn.

#### Scenario: More food
- **GIVEN** a city with free grass and forest around it
- **WHEN** I change its aim from work to food
- **THEN** its food in a turn is not less than before, and the panel shows it

### Requirement: Growth and hunger
Each citizen MUST eat two food in a turn. What is left MUST be stored, and a full store MUST add a citizen and be emptied. When the store cannot feed the city, it MUST lose a citizen, but never the last. A city MUST NOT grow beyond 8 without an aqueduct, or beyond 16.

#### Scenario: A full store
- **GIVEN** a city of size 2 whose store will be full with this turn's food
- **WHEN** the turn ends
- **THEN** its size is 3

#### Scenario: Hunger
- **GIVEN** a city of size 3 with an empty store and too little food
- **WHEN** the turn ends
- **THEN** its size is 2

### Requirement: Building
A city MUST put its work into one unit or building at a time, chosen by the person from what the people's discoveries allow. When the cost is reached it MUST be there, and work left over MUST be kept. A building MUST be in a city once at most. Settlers MUST cost the city a citizen, and a city of size 1 MUST wait with them.

#### Scenario: A unit is ready
- **GIVEN** a city whose work reaches the cost of archers in this turn
- **WHEN** the turn ends
- **THEN** archers are in the city, and a message says so

#### Scenario: Not discovered
- **GIVEN** a people without bronze
- **WHEN** I look at what a city can build
- **THEN** spearmen are not in the list

### Requirement: Buildings
There MUST be five buildings, each with one use: a granary keeps half of the food store when a city grows, walls double the defense, a library adds half to the knowledge, a mill adds half to the work, and an aqueduct lets a city grow beyond 8.

#### Scenario: A granary
- **GIVEN** a city with a granary
- **WHEN** it grows
- **THEN** half of the food that it needed is still in the store

### Requirement: Upkeep
A people MUST have two units free for each city, and pay for none while it has no city. Every further unit MUST take one work in a turn from the cities. When a people cannot pay, units MUST be disbanded until it can, and a message MUST say so. Its last unit in a city MUST be the last to go.

#### Scenario: Too many units
- **GIVEN** a people with one city, five units, and two work in a turn
- **WHEN** the turn ends
- **THEN** one unit is disbanded, and a message names it

#### Scenario: Before the first city
- **GIVEN** a people with settlers and warriors and no city
- **WHEN** the turn ends
- **THEN** both are still there

### Requirement: Discoveries
There MUST be 20 discoveries in a tree from the first tools to the steam engine. A people MUST work on one whose needs it has, with the knowledge of all its cities. When the cost is reached, the people has it, and work left over counts for the next. Each MUST give a unit, a building, work on the land, more from the land, or longer sight.

#### Scenario: A discovery is made
- **GIVEN** a people whose knowledge reaches the cost of pottery in this turn
- **WHEN** the turn ends
- **THEN** its cities can build granaries
- **AND** the person is told so with a sentence about pottery, and asked what comes next

#### Scenario: Something is missing
- **GIVEN** a people without writing
- **WHEN** I look at what can be discovered
- **THEN** paper is not among it

### Requirement: The tree is shown
The person MUST be able to look at all discoveries at any time: which are made, which are possible now, what each needs, and all that it gives.

#### Scenario: Looking ahead
- **WHEN** I open the tree and move to gunpowder
- **THEN** it says what gunpowder needs and what it gives

### Requirement: Moving
A unit MUST move to any of its eight neighbors for the moves that the terrain costs, and may always take one step in a turn if it has not moved. Water, the edge, and a second people in a sector MUST be refused with a reason, unless the step is an attack. A people MUST have at most 24 units.

#### Scenario: Into the hills
- **GIVEN** warriors with one move that have not moved, and hills that cost two
- **WHEN** they step into the hills
- **THEN** they are there, and have no moves left

#### Scenario: Into the water
- **GIVEN** warriors beside water
- **WHEN** they step into the water
- **THEN** a message says why they cannot, and they stay

### Requirement: Battles
A step onto a unit of another people or of barbarians MUST be a battle with the best defender there. Attack, defense, health, terrain, walls, kinds, support, experience and chance decide it, and the loser MUST be gone. The winner MUST keep the health that is left, and units that did not move in a turn MUST recover some. Settlers and scouts cannot attack.

#### Scenario: Far stronger
- **GIVEN** 100 battles of healthy knights against warriors on grass
- **WHEN** all are fought
- **THEN** the knights win at least 90

#### Scenario: Better ground
- **GIVEN** 100 battles of swordsmen against spearmen on grass, and 100 against spearmen in hills
- **WHEN** all are fought
- **THEN** the swordsmen win fewer in the hills

### Requirement: Chances are shown
Before an attack the person MUST be asked, and the question MUST say who defends and whether the battle is likely to be won, open or likely to be lost. Any key but `y` MUST leave all as it was.

#### Scenario: Thinking again
- **WHEN** I step onto a rival's unit and answer `n`
- **THEN** nothing has changed

### Requirement: Taking a city
A unit that can attack and enters a rival's city without defenders MUST take it. The city MUST lose a citizen, its walls and what it was building, and a city of size 1 MUST be destroyed.

#### Scenario: A city falls
- **GIVEN** a city of the rival of size 4 without a unit in it
- **WHEN** my swordsmen enter it
- **THEN** it is mine with size 3

### Requirement: The rival
Each of the machine's three peoples MUST follow the same rules, costs and orders as the person. It MUST found cities, build, work on the land, make discoveries, build roads, defend its cities and attack any other people. The documentation MUST say that it knows the whole map.

#### Scenario: Left alone
- **WHEN** the machine plays all four peoples for 100 turns, in 20 games
- **THEN** in each game every people that still has a city has eight discoveries or more
- **AND** at least three peoples have two cities or more

### Requirement: Time of a turn
The end of a turn MUST take at most 10 seconds at 1.023 MHz until the person can go on, with four peoples of 12 cities and 24 units each and eight barbarians. Meanwhile the screen MUST say which people is thinking.

#### Scenario: A full world
- **GIVEN** four peoples of 12 cities and 24 units each, and eight barbarians
- **WHEN** I end the turn
- **THEN** the next key is taken within 10,230,000 cycles

### Requirement: Units that wait
The person MUST be able to go to the next unit with moves left, have a unit skip a turn, and have it guard until a rival comes in sight. Ending the turn while units have moves MUST NOT need an answer.

#### Scenario: On guard
- **GIVEN** archers on guard
- **WHEN** I ask for the next unit
- **THEN** the archers are passed over

### Requirement: Help
`?` MUST show all keys, and the panel MUST always name the most useful ones for what is under the cursor.

#### Scenario: Settlers under the cursor
- **WHEN** the cursor is on my settlers
- **THEN** the panel names the key that founds a city

### Requirement: The end
The game MUST end when the person has neither a city nor settlers, when no rival has either, when a people discovers the steam engine, or after turn 200, when points for citizens and discoveries decide. A page MUST say who won, how, and the points of all four.

#### Scenario: Steam
- **GIVEN** a rival needs one turn for the steam engine
- **WHEN** I end the turn
- **THEN** a page says that this rival has won with it, with the points of all four

#### Scenario: One rival is gone
- **GIVEN** the last city of one rival, which has no settlers, and two rivals with cities
- **WHEN** I destroy that city
- **THEN** a message says that this people is gone, and the game goes on

### Requirement: Saving
`:w` MUST save the game, `:q` leave when nothing has changed since, `:wq` do both, and `:q!` leave without saving. When there is a saved game, `ages` MUST ask whether to go on with it. A game gone on with MUST be as if it had not been left. A game that has ended MUST remove its file.

#### Scenario: Going on
- **GIVEN** a game saved in turn 30
- **WHEN** I leave, start `ages`, go on, and end the turn
- **THEN** all is as in the same game that was not left

### Requirement: Files that cannot be used
A saved game that is short, changed or of another version MUST be refused with a message, and a new game offered. When saving fails, a message MUST say so, and the older saved game MUST still be there. Without its file of pictures `ages` MUST name the file and end with status 1.

#### Scenario: A full disk
- **GIVEN** a saved game and a disk without room
- **WHEN** I enter `:w`
- **THEN** a message says that the game is not saved, and the older one can still be loaded

### Requirement: Leaving
When the program ends, the shell MUST have its text page and its colors back.

#### Scenario: Back in the shell
- **WHEN** I leave with `:q!`
- **THEN** the shell's page is shown with the colors it had before

### Requirement: Scouts
Every people MUST be able to build scouts from the start. They move two sectors over any land, whatever it costs others, and cannot attack.

#### Scenario: Through the mountains
- **GIVEN** scouts beside two sectors of mountains in a row
- **WHEN** they step into the first and then into the second
- **THEN** they are in the second in the same turn

### Requirement: Peoples meet early
In at least 16 of 20 games that the machine plays for all four, the people in the person's place MUST have seen a unit or city of another people by turn 30, and have fought a battle by turn 30, with a people or with barbarians.

#### Scenario: Thirty turns
- **WHEN** 20 games from different seeds are played for 30 turns
- **THEN** in at least 16 the person's people has seen another people
- **AND** in at least 16 it has fought

### Requirement: Kinds against kinds
Spearmen MUST defend twice as well against chariots and knights as against others.

#### Scenario: Riders and spears
- **GIVEN** 100 battles of chariots against spearmen on grass, and 100 of swordsmen, which attack a little better
- **WHEN** all are fought
- **THEN** the chariots win fewer than half as many as the swordsmen

### Requirement: Support
Each further unit of the attacker's people that can attack and is beside the defender MUST add a quarter to the attack, up to a half.

#### Scenario: From three sides
- **GIVEN** 100 battles of archers alone against archers on grass, and 100 with two more archers of theirs beside the defender
- **WHEN** all are fought
- **THEN** the attackers win more of those with support

### Requirement: Veterans
A unit that wins a battle MUST become a veteran, which adds a quarter to its attack and defense for as long as it lives. The panel MUST say so.

#### Scenario: After a victory
- **GIVEN** archers of mine that won a battle
- **WHEN** the cursor is on them
- **THEN** the panel calls them veterans

### Requirement: A battle is shown
An attack of the person MUST be shown round by round, with the health of both as bars, in at most three seconds. A key MUST skip to its end, and does nothing else. The question before an attack MUST name what helps each side.

#### Scenario: Watching
- **WHEN** I attack and press nothing
- **THEN** the bars of both get shorter round by round, and then a message says who won

#### Scenario: In a hurry
- **WHEN** I press a key after the first round
- **THEN** the end of the battle is shown at once, and no unit has moved by that key

### Requirement: Roads
Settlers MUST be able to make a road on any land in two turns once their people has the wheel. A step from a road or city to a road or city beside it MUST take a third of a move, for units of all peoples. Roads MUST be shown on the land that the person knows.

#### Scenario: Along a road
- **GIVEN** warriors with one move on a road that goes on for three sectors, over hills too
- **WHEN** they step along it three times
- **THEN** they are at its end in the same turn, and have no moves left

#### Scenario: Before the wheel
- **GIVEN** settlers of a people without the wheel
- **WHEN** I press `O`
- **THEN** a message says what is missing, and the settlers keep their moves

### Requirement: Going far
The person MUST be able to send a unit to a sector under the cursor that they know. It goes there by itself turn after turn, around water and along roads that lead all the way, and stops when it is there, when there is no way, or when a unit of another people or barbarians come in sight. A message MUST say why it stopped.

#### Scenario: A long way
- **GIVEN** warriors sent to a city of mine nine sectors away over grass
- **WHEN** nine turns have ended
- **THEN** they are in the city, and asked for no orders on the way

#### Scenario: Along the road
- **GIVEN** warriors in a city of mine, and a road to another one that is longer than the way over the grass
- **WHEN** I send them there
- **THEN** they go along the road

#### Scenario: Somebody is there
- **GIVEN** settlers on their way
- **WHEN** a rival's unit comes in sight of them
- **THEN** they stop, and a message says so

### Requirement: Rest
A unit that did not move in a turn MUST get two health back, and four in a city. The person MUST be able to let a unit rest, which then is not asked for orders until it is healthy or a unit of another people or barbarians come in sight. The panel MUST say that it rests.

#### Scenario: Until it is healthy
- **GIVEN** archers of mine in the open with a health of 4 of 10
- **WHEN** I press `r` and end three turns
- **THEN** their health is 10, and they can be asked for orders again

#### Scenario: In a city
- **GIVEN** two units with a health of 2, one in a city of mine and one on grass
- **WHEN** neither moves in a turn
- **THEN** the one in the city has 6, and the other 4

### Requirement: Work on the land
Settlers MUST be able to make fields on grass, plain and desert once their people has farming, and mines in hills and mountains once it has masonry. It MUST take them four turns, and they stay. Fields MUST give a food more and mines two work more to whoever works the sector.

#### Scenario: Fields are ready
- **GIVEN** settlers on plain that began to make fields four turns ago
- **WHEN** the turn ends
- **THEN** the sector gives a food more, and the settlers can have orders again

#### Scenario: Not possible
- **GIVEN** settlers in a forest
- **WHEN** I press `I`
- **THEN** a message says that nothing can be made here, and the settlers keep their moves

#### Scenario: Called away
- **GIVEN** settlers that have made fields for two turns
- **WHEN** they move away
- **THEN** the sector is as it was

### Requirement: Guards inland
Each game MUST begin with four barbarians on land between the peoples, at least six sectors from where any of them begins. They stay where they are and attack who comes beside them. Who beats a barbarian MUST get 10 gold.

#### Scenario: A reward
- **GIVEN** a barbarian on guard, and a people with 5 gold
- **WHEN** archers of that people beat it
- **THEN** the people has 15 gold, and a message says so

### Requirement: Barbarians
From turn 20 on, groups of two or three barbarians MUST land now and then on a coast that the person does not see, at least five sectors from every city. They MUST attack all peoples and go for the nearest city. There MUST be at most eight with those on guard, with units no better than what most peoples can build.

#### Scenario: No landing at first
- **WHEN** 20 games are played for 19 turns
- **THEN** there is no barbarian in any of them but those on guard

#### Scenario: They come
- **WHEN** the same games are played for 100 turns
- **THEN** barbarians have landed in each of them, never more than eight at a time

### Requirement: Plunder
Barbarians who enter a city without defenders MUST take half of its people's gold and a citizen, and are then gone. A city of size 1 MUST be destroyed. Barbarians never hold a city.

#### Scenario: A plundered city
- **GIVEN** a city of mine of size 4 without a unit, and 40 gold
- **WHEN** barbarians enter it
- **THEN** it is still mine with size 3, I have 20 gold, those barbarians are gone, and a message says so

### Requirement: Treasury
Each people MUST have one treasury of gold, which the panel shows for the person. Beating a barbarian fills it, and plunder empties it by half.

#### Scenario: At the start
- **WHEN** a new game begins
- **THEN** the panel shows 0 gold
