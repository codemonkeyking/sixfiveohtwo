# Spec Delta

## Purpose

A game of nations for one person, an example in C: a realm grows by its farms, mines and towns, and fights with its armies against three realms that the machine leads by the same rules.

## ADDED Requirements

### Requirement: Start
`realms` MUST ask which people the person leads, humans, elves, dwarves or orcs, and then show a new game in which the machine leads the other three. Esc at the question MUST end the program with status 0. Any argument MUST print how to use the program and end with status 1.

#### Scenario: A new game
- **WHEN** I enter the shell command `realms` and choose the dwarves
- **THEN** the page shows the town of the dwarves with the cursor on it, and season 1

#### Scenario: A wrong argument
- **WHEN** I enter the shell command `realms -x`
- **THEN** a line with `-x` and the usage is printed
- **AND** the status is 1

### Requirement: The map
Each new game MUST have another map of 64×40 sectors of water, plain, forest, hills and mountains, with water at its edges. Each realm MUST begin with one town, and a way over land MUST lead from each town to every other. No two of these towns MUST be closer than 14 sectors, counted as the larger of the two distances in columns and rows.

#### Scenario: Many maps
- **WHEN** 20 maps are made from different seeds
- **THEN** in each the four towns are joined by land and at least 14 sectors apart

### Requirement: What a person sees
A sector MUST be blank until it has been within two sectors of the person's land or armies. After that its terrain and its owner as last seen MUST stay on the map. Armies of others MUST be shown only while they are within two sectors of the person's land or armies.

#### Scenario: An army goes ahead
- **WHEN** an army of mine moves a sector into blank land
- **THEN** the sectors within two of it are shown

#### Scenario: An enemy leaves
- **GIVEN** an army of the orcs two sectors from my land
- **WHEN** it moves out of sight
- **THEN** the map no longer shows it

### Requirement: Use of a sector
The person MUST be able to make a sector of their own a farm, a mine or a town, for gold that is taken at once. Water and mountains MUST NOT become farms or towns, and only hills and mountains MUST become mines. A town MUST stay a town. An order that is not possible MUST change nothing and say why.

#### Scenario: A farm
- **GIVEN** a plain sector of mine and enough gold
- **WHEN** I press `F` on it
- **THEN** it is a farm and the gold is less by the price

#### Scenario: Not enough gold
- **GIVEN** a plain sector of mine and less gold than a town costs
- **WHEN** I press `T` on it
- **THEN** a message says what a town costs, and nothing else changes

### Requirement: Food and gold
At the end of a season farms MUST yield food by their people and soil, mines gold by their people and ore, and towns gold by their people. Then people and soldiers MUST eat, and soldiers be paid. What is left MUST be kept for the next season.

#### Scenario: A quiet season
- **GIVEN** a realm with a farm, a mine, a town and an army
- **WHEN** the season ends
- **THEN** its food and gold have changed by exactly what the panel had forecast

### Requirement: Growth
At the end of a season in which there was food for all, the people of each owned sector MUST grow in number, up to a limit that its use and terrain set. People over the limit MUST move to neighboring sectors of the same realm that have room.

#### Scenario: A full farm
- **GIVEN** a farm at its limit beside a sector of the same realm with room
- **WHEN** a season with enough food ends
- **THEN** the farm is at its limit and the neighbor has more people

### Requirement: Hunger
When the food does not suffice, it MUST be used up, people and soldiers MUST become fewer by the share that is missing, up to a quarter, and sectors without an army MUST revolt by a chance that grows with that share. A sector in revolt MUST belong to nobody. The town a realm began with MUST NOT revolt.

#### Scenario: No food
- **GIVEN** a realm without food and without farms
- **WHEN** the season ends
- **THEN** it has a quarter fewer people and soldiers, and food 0
- **AND** a message tells me of the hunger, if the realm is mine

### Requirement: Debt
When the gold does not suffice to pay all soldiers, it MUST be used up, and of each army the share that was not paid MUST leave, up to half of it. Gold MUST never be less than 0.

#### Scenario: Too many soldiers
- **GIVEN** a realm with half of the gold that its soldiers cost
- **WHEN** the season ends
- **THEN** each of its armies is half as large, and its gold is 0

### Requirement: Raising soldiers
The person MUST be able to raise soldiers in a town, for gold and out of its people, who become fewer by that number. New soldiers MUST join an army of the realm that is there, or else be a new one, and MUST NOT move in that season. A realm MUST have at most 16 armies.

#### Scenario: A new army
- **GIVEN** a town of mine with 400 people and enough gold
- **WHEN** I raise 100 soldiers in it
- **THEN** the town has 300 people and an army of 100

#### Scenario: A seventeenth army
- **GIVEN** a realm with 16 armies, none of them in its town
- **WHEN** I raise soldiers in the town
- **THEN** a message says that there are 16 armies, and nothing else changes

### Requirement: Moving
An army MUST have moves for each season, and a step to one of the four neighbors MUST take as many as the terrain there costs. Armies MUST NOT enter water. An army that enters a sector with an army of another realm MUST have no moves left, and MUST NOT leave it before they have fought. The moves that are left MUST be shown while an army moves.

#### Scenario: Into the hills
- **GIVEN** an army of mine with moves for a step into the hills
- **WHEN** I take it with `m` and press the key of that direction
- **THEN** it is in the hills and has as many moves less as hills cost

#### Scenario: Into the water
- **WHEN** I move an army towards water
- **THEN** it stays where it is and keeps its moves

### Requirement: Joining and splitting
An army that enters a sector with another one of its realm MUST join it, with the smaller number of moves of the two. The person MUST be able to split off a number of soldiers from an army that is taken, which then moves alone.

#### Scenario: Split
- **GIVEN** an army of 200
- **WHEN** I split off 50 and move them a sector
- **THEN** there are an army of 150 where it was and one of 50 beside it

### Requirement: Battles
When all realms have moved, armies of different realms in one sector MUST fight until those of one are left. Numbers, people, terrain and chance MUST decide. The defender, who is the owner of the sector or else who was there first, MUST gain from forest, hills, mountains and towns. The winner MUST lose soldiers too, more against a stronger enemy.

#### Scenario: Many against few
- **GIVEN** an army with ten times the strength of its enemy
- **WHEN** they fight 100 times from different seeds
- **THEN** it wins each time and keeps most of its soldiers

#### Scenario: The better ground
- **GIVEN** two armies of one size and one people, the defender in the hills
- **WHEN** they fight 100 times from different seeds
- **THEN** the defender wins more often than not, but not each time

### Requirement: Retreat
An army that loses a battle MUST go, with the soldiers it has left, to a neighboring sector that belongs to its realm and has no enemy army. Without such a sector it MUST be gone.

#### Scenario: Nowhere to go
- **GIVEN** an army deep in the land of others
- **WHEN** it loses a battle
- **THEN** it no longer exists

### Requirement: Taking land
After the battles, an army of at least 20 soldiers MUST take the sector where it stands, if the sector is not of its realm. A town MUST only be taken by at least a tenth as many soldiers as it has people. A sector that is taken from another realm MUST keep its use, and lose a quarter of its people.

#### Scenario: Free land
- **WHEN** a season ends with an army of 20 of mine on land of nobody
- **THEN** the sector is mine

#### Scenario: Too few for a town
- **GIVEN** a town of the elves with 500 people and no army
- **WHEN** a season ends with 40 soldiers of mine in it
- **THEN** it still belongs to the elves

### Requirement: Four peoples
Each people MUST have one strength that the others lack: humans grow faster, elves yield more food and move through forest as through plains, dwarves yield more gold and gain more from hills and mountains, and orcs fight better in attack and are cheaper to raise. The question at the start MUST name these.

#### Scenario: Elves in the forest
- **WHEN** an army of elves and one of orcs each move into a forest
- **THEN** the elves have used the moves of a plain, and the orcs more

### Requirement: Realms of the machine
The realms that the machine leads MUST give the same orders as a person, at the same prices and under the same rules, with no gift of gold, food or soldiers. They MUST use their land, raise and move armies, take land, defend their towns, and fight each other as well as the person.

#### Scenario: Left alone
- **WHEN** four realms of the machine play 40 seasons
- **THEN** each that still exists has more sectors than at the start
- **AND** there has been a battle

#### Scenario: A town in danger
- **GIVEN** a realm with an army three sectors from its town, and a weaker enemy beside the town
- **WHEN** the machine moves that realm
- **THEN** its army goes towards the town

### Requirement: The end of a season
`E` MUST end the season: the other realms give their orders, then battles, land, food and gold are settled for all. The page MUST name the realm that is thinking. After it, messages MUST tell the person of their battles, of sectors gained and lost, of hunger, debt and revolts, one at a time when they do not fit.

#### Scenario: A battle of mine
- **WHEN** a season ends in which an army of mine has won a battle
- **THEN** a message names the enemy, the winner, and the losses of both sides

### Requirement: Time for a season
The time from `E` until the person can give orders again MUST be at most 20 seconds of machine time at 1.023 MHz, not counting what waits for a key, with four realms of 16 armies each. A cursor key MUST be answered within a tenth of a second.

#### Scenario: A full world
- **GIVEN** four realms with 16 armies each and all land taken
- **WHEN** I press `E`
- **THEN** I can move the cursor within 20 seconds of machine time

### Requirement: The page
The page MUST show all 64 columns of the map and 22 of its rows, which follow the cursor. A panel beside it MUST show the season, food, gold and the change of both to expect, and for the sector under the cursor its terrain, owner, use, people, soil, ore and army, as far as they are known.

#### Scenario: Beyond the last row
- **GIVEN** the cursor in the last row of the page and more rows of the map below
- **WHEN** I press `j`
- **THEN** the map scrolls, and the cursor is one row of the map lower

### Requirement: Views without color
`V` MUST change between views of the map: terrain and armies, the use of sectors, and owners, each with a letter or sign for each kind. Everything that a color tells MUST also be told by a sign in one of the views or by the panel.

#### Scenario: Owners
- **WHEN** I choose the view of owners
- **THEN** each known sector of the orcs shows `o`

### Requirement: Keys for the cursor
`h`, `j`, `k`, `l` and the arrows MUST move the cursor by a sector, `H`, `J`, `K` and `L` by eight, and it MUST stop at the edges. `w` and `b` MUST go to the next and the previous army of the person that has moves left. `?` MUST show all keys, and any key MUST bring the map back.

#### Scenario: The next army
- **GIVEN** two armies of mine with moves left
- **WHEN** I press `w` twice
- **THEN** the cursor has been on both

### Requirement: Commands with a colon
`:w` MUST save the game, `:q` leave it, `:wq` do both, and `:q!` leave without saving. `:q` MUST refuse with a message when something has changed since the last save. Another command MUST be named in a message and change nothing. Leaving MUST restore the colors and the page of the shell and end with status 0.

#### Scenario: Not saved
- **GIVEN** a game in which I have made a farm since the last save
- **WHEN** I enter `:q`
- **THEN** a message says that the game is not saved and names `:q!`, and the game goes on

### Requirement: A saved game
There MUST be one saved game. `realms` MUST ask whether to go on with it when there is one, and the game MUST then go on exactly as if it had not been left, chance included. A game that has ended MUST remove it. A file of another version, or a damaged one, MUST be refused with a message, and a new game be offered.

#### Scenario: Going on
- **GIVEN** a game that was saved and one that went on without a pause from the same place
- **WHEN** the same orders are given in both and the season ends
- **THEN** both are the same

#### Scenario: A short file
- **GIVEN** a saved game of which the last half is missing
- **WHEN** I start `realms`
- **THEN** a message says that it cannot be used, and I am asked for my people

#### Scenario: The disk refuses
- **GIVEN** a saved game
- **WHEN** a later `:w` cannot write its file
- **THEN** a message says so, the game goes on, and the older saved game is still there

### Requirement: The end of a game
A realm without a town MUST be gone: its armies disband and its land belongs to nobody. The game MUST end when the person's realm is gone, when it is the only one left, or after season 100. Then the page MUST show the realms in order of their points, which count people, sectors, towns and gold.

#### Scenario: The last town
- **GIVEN** the elves with one town
- **WHEN** I take it
- **THEN** a message says that the elves are gone, and none of their armies is left

#### Scenario: Season 100
- **WHEN** season 100 ends with three realms left
- **THEN** the page shows their points, the most first, and says who has won
